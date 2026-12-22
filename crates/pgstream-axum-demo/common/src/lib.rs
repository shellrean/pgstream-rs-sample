use serde::{Deserialize, Serialize};

pub const TOPIC_TRANSACTION_CREATED: &str = "transaction.created";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionCreated {
    #[serde(default)]
    pub id: String,
    pub email: String,
    pub amount: u64,
    #[serde(default)]
    pub fail: bool,
}

pub fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();
}

pub fn pgstream_addr() -> String {
    std::env::var("PGSTREAM_ADDR").unwrap_or_else(|_| "127.0.0.1:9092".into())
}
