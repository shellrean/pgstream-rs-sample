use common::{TransactionCreated, init_tracing, pgstream_addr};
use pgstream_client::prelude::*;
use tracing::info;

#[listen(
    topic = "transaction.created",
    group = "analytics-service",
    auto_create = true,
    offset_reset = "earliest",
    concurrency = 2
)]
async fn on_transaction(ctx: MessageContext, Json(event): Json<TransactionCreated>) -> ListenerResult {
    info!(offset = ctx.offset, id = %event.id, amount = event.amount, "Metrics recorded");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    init_tracing();
    info!("Starting Analytics Service...");

    PgStreamApp::connect(&pgstream_addr())
        .await?
        .listener(on_transaction)
        .run_until_ctrl_c()
        .await?;

    Ok(())
}
