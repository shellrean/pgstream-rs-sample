use common::{TransactionCreated, init_tracing, pgstream_addr};
use pgstream_client::prelude::*;
use tracing::{error, info, warn};

#[listen(
    topic = "transaction.created",
    group = "notification-service",
    auto_create = true,
    offset_reset = "earliest",
    max_retries = 3,
    retry_backoff_ms = 200,
    dlq = "transaction.created.notification.dlq"
)]
async fn on_transaction(ctx: MessageContext, Json(event): Json<TransactionCreated>) -> ListenerResult {
    if event.fail {
        warn!(offset = ctx.offset, attempt = ctx.attempt, id = %event.id, "SMTP timeout (simulated)");
        return Err("simulated SMTP timeout".into());
    }

    info!(offset = ctx.offset, id = %event.id, email = %event.email, amount = event.amount, "Receipt sent");
    Ok(())
}

#[listen(
    topic = "transaction.created.notification.dlq",
    group = "notification-dlq-monitor",
    auto_create = true,
    offset_reset = "earliest"
)]
async fn on_dlq(ctx: MessageContext, Json(event): Json<TransactionCreated>) {
    let reason = ctx
        .headers
        .get("x-pgstream-error")
        .map(String::as_str)
        .unwrap_or("unknown");

    error!(dlq_offset = ctx.offset, id = %event.id, email = %event.email, reason, "Moved to DLQ");
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    init_tracing();
    info!("Starting Notification Service...");

    PgStreamApp::connect(&pgstream_addr())
        .await?
        .listener(on_transaction)
        .listener(on_dlq)
        .run_until_ctrl_c()
        .await?;

    Ok(())
}
