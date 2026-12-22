# pgstream + Axum Demo: `transaction.created`

Contoh implementasi event-driven architecture memakai **Axum 0.8** dan **`pgstream-client`** (dari crates.io) yang dipisah menjadi **5 crate independen** dalam satu Cargo workspace (`learn-tokio`):

```text
                        POST /transactions
                                │
                                ▼
                    ┌───────────────────────┐
                    │  transaction-service  │  (Axum HTTP API)
                    └───────────┬───────────┘
                                │ publish("transaction.created")
                                ▼
                    ┌───────────────────────┐
                    │    pgstream-server    │◄──► PostgreSQL
                    └─┬─────────┬─────────┬─┘
                      │         │         │  (3 Consumer Groups independen)
          ┌───────────┘         │         └────────────┐
          ▼                     ▼                      ▼
┌───────────────────┐ ┌───────────────────┐ ┌─────────────────────┐
│notification-service│ │ analytics-service │ │   audit-service     │
│ (retry 3× + DLQ)  │ │ (concurrency = 2) │ │ (immutable log)     │
└───────────────────┘ └───────────────────┘ └─────────────────────┘
```

## Struktur Crates

| Crate | Path | Peran |
| :--- | :--- | :--- |
| `common` | `crates/pgstream-axum-demo/common` | Shared event `TransactionCreated`, konstanta topic, `init_tracing`, `pgstream_addr` |
| `transaction-service` | `crates/pgstream-axum-demo/transaction-service` | Axum HTTP API (`POST /transactions`) yang mem-publish event |
| `notification-service` | `crates/pgstream-axum-demo/notification-service` | Consumer group `notification-service` (retry 3× + DLQ) & `notification-dlq-monitor` |
| `analytics-service` | `crates/pgstream-axum-demo/analytics-service` | Consumer group `analytics-service` (`concurrency = 2`) untuk agregasi metrik |
| `audit-service` | `crates/pgstream-axum-demo/audit-service` | Consumer group `audit-trail-service` untuk pencatatan audit trail |

## 1. Jalankan `pgstream-server` + PostgreSQL

```bash
# Opsi A: pakai docker compose dari repo pgstream
cd /Users/kuswandi/Documents/development/rust-libraries/pgstream
docker compose up -d

# Opsi B: pakai PostgreSQL lokal
DATABASE_URL="postgres://kuswandi@localhost:5432/postgres" \
  cargo run -p pgstream-server -- --listen 127.0.0.1:9092
```

## 2. Jalankan Masing-Masing Service (4 Terminal)

```bash
# Terminal 1: Transaction API (Axum)
cargo run -p transaction-service

# Terminal 2: Notification Service (+ DLQ Monitor)
cargo run -p notification-service

# Terminal 3: Analytics Service
cargo run -p analytics-service

# Terminal 4: Audit Trail Service
cargo run -p audit-service
```

## 3. Kirim Event Transaksi via `curl`

### Transaksi Normal (semua 3 service langsung terima & proses)

```bash
curl -s -X POST http://127.0.0.1:3000/transactions \
  -H 'content-type: application/json' \
  -d '{"email": "budi@example.com", "amount": 45000}' | jq
```

### Simulasi Gagal di Notification Service (Demo Retry 3× -> DLQ!)

`analytics-service` & `audit-service` tetap sukses, sementara `notification-service` akan retry 3× lalu memindahkan event ke topic `transaction.created.notification.dlq`:

```bash
curl -s -X POST http://127.0.0.1:3000/transactions \
  -H 'content-type: application/json' \
  -d '{"email": "siti@example.com", "amount": 120000, "fail": true}' | jq
```

### Inspeksi Langsung di PostgreSQL

```sql
SELECT topic, msg_offset, convert_from(msg_key, 'UTF8') AS key, headers, convert_from(payload, 'UTF8') AS payload
FROM pgstream_messages
ORDER BY topic, msg_offset;

SELECT * FROM pgstream_consumer_offsets ORDER BY group_id, topic;
```
