use common::{TransactionCreated, init_tracing, pgstream_addr};
use pgstream_client::prelude::*;
use tracing::info;

#[listen(
    topic = "transaction.created",
    group = "audit-trail-service",
    auto_create = true,
    offset_reset = "earliest"
)]
async fn on_transaction(ctx: MessageContext, Json(event): Json<TransactionCreated>) -> ListenerResult {
    info!(
        offset = ctx.offset,
        ts = ctx.timestamp_ms,
        id = %event.id,
        email = %event.email,
        amount = event.amount,
        "Audit logged"
    );
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    init_tracing();
    info!("Starting Audit Service...");

    PgStreamApp::connect(&pgstream_addr())
        .await?
        .listener(on_transaction)
        .run_until_ctrl_c()
        .await?;

    Ok(())
}
