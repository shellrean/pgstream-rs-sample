use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use common::{TOPIC_TRANSACTION_CREATED, TransactionCreated, init_tracing, pgstream_addr};
use pgstream_client::{PgStreamClient, PublishMessage};
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tracing::info;
use uuid::Uuid;

async fn create_transaction(
    State(client): State<PgStreamClient>,
    Json(mut event): Json<TransactionCreated>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, String)> {
    if event.id.is_empty() {
        event.id = Uuid::new_v4().to_string();
    }

    let payload = serde_json::to_vec(&event)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let msg = PublishMessage::new(payload).with_key(event.email.clone());
    let ack = client
        .publish(TOPIC_TRANSACTION_CREATED, msg)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e.to_string()))?;

    info!(id = %event.id, offset = ack.base_offset, "Published transaction.created");

    Ok((
        StatusCode::CREATED,
        Json(json!({ "id": event.id, "offset": ack.base_offset })),
    ))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    init_tracing();

    let client = PgStreamClient::connect(&pgstream_addr()).await?;
    let app = Router::new()
        .route("/transactions", post(create_transaction))
        .with_state(client);

    let listener = TcpListener::bind("127.0.0.1:3000").await?;
    info!("Transaction Service listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await?;
    Ok(())
}
