# Backend readiness: Rust + SQLx

| MySQL | Rust | SQLx note |
|---|---|---|
| `BIGINT UNSIGNED` | `u64` | SQLx MySQL unsigned mapping; public IDs can be decimal strings in JSON if JS precision matters. |
| `SMALLINT UNSIGNED` | `u16` | lookup key. |
| `VARCHAR/TEXT` | `String` | `Option<String>` when nullable. Validate lengths in request DTOs. |
| `BOOLEAN` | `bool` | MySQL alias TINYINT(1). |
| `DECIMAL(15,2)`, `DECIMAL(15,3)` | `rust_decimal::Decimal` | Enable SQLx `rust_decimal` support and serialize decimals as strings in JSON where precision matters; never convert money to f64. Add dependency in backend, not frontend. |
| `DATE` | `chrono::NaiveDate` | calendar day, not an instant. |
| `DATETIME(6)` UTC | `chrono::NaiveDateTime` | MySQL DATETIME is timezone-naive; application contract mandates UTC. Validate/convert at boundary. |
| `JSON` | `serde_json::Value` | Optional metadata/audit diff only. |
| `CHAR(3)` | validated currency newtype / `String` | Currently check limits values to IDR. |
| status `VARCHAR` + CHECK | Rust enum (`sqlx::Type` not required) | Convert/validate codes in model layer; unknown DB code should be a controlled error. |

Suggested row shapes (illustrative only):

```rust
use chrono::{NaiveDate, NaiveDateTime};
use rust_decimal::Decimal;

pub struct CommodityRow { pub id: u64, pub slug: String, pub name: String, pub category_id: u16, pub base_unit_id: u16 }
pub struct PriceObservationRow { pub id: u64, pub commodity_id: u64, pub region_id: u64, pub market_id: Option<u64>, pub price_amount: Decimal, pub currency: String, pub observed_at: NaiveDateTime, pub verification_state: String, pub publication_state: String }
pub struct FarmerRow { pub id: u64, pub user_id: u64, pub region_id: u64, pub farm_name: Option<String>, pub is_public: bool }
pub struct HarvestRow { pub id: u64, pub farmer_id: u64, pub commodity_id: u64, pub harvest_date: NaiveDate, pub actual_quantity: Option<Decimal>, pub unit_id: u16, pub status: String }
pub struct SalesTransactionRow { pub id: u64, pub seller_farmer_id: u64, pub harvest_id: Option<u64>, pub quantity: Decimal, pub unit_price: Decimal, pub total_amount: Decimal, pub transaction_at: NaiveDateTime, pub verification_state: String }
pub struct CommunityReportRow { pub id: u64, pub public_id: String, pub reporter_user_id: Option<u64>, pub reported_price: Decimal, pub observed_at: NaiveDateTime, pub status: String, pub resulting_observation_id: Option<u64> }
```

Use SQLx `query_as!` offline metadata/prepare in backend CI once DB schema is available. For create-report approval use explicit `BEGIN`, locking row, idempotency check, insert observation/review/audit, update report and `COMMIT`; rollback on any error.
