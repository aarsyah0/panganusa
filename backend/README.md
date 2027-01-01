# PANGANUSA Backend Foundation

Axum/Tokio REST API foundation for local XAMPP MariaDB. It includes cookie sessions, permission guarded commodity writes, public commodity/region/market/price reads, and versioned health endpoints. It is a development foundation; the remaining business domains are not implemented yet.

## Requirements

- Rust stable (the checked environment uses 1.85.0; Cargo.lock pins compatible transitive crates).
- XAMPP MariaDB 10.4.28 at `127.0.0.1:3306`.
- Development database `panganusa_dev` with the Phase 2 schema.

## Quick start

```sh
cd backend
cp .env.example .env
# Edit DATABASE_URL for your actual local XAMPP credentials.
cargo run
```

The application validates configuration, opens a SQLx MySQL-compatible pool, probes `SELECT 1`, binds to `127.0.0.1:8080`, and shuts down cleanly on Ctrl-C/SIGTERM. Test:

```sh
curl -i http://127.0.0.1:8080/api/v1/health/live
curl -i http://127.0.0.1:8080/api/v1/health/ready
```

`live` does not depend on MariaDB; `ready` runs a DB probe. Do not commit `.env`.

## Migrations

Schema migrations remain in `../database/migrations` and are embedded by the `migrate` binary. The binary applies them only to an empty schema (or an existing schema with SQLx ledger) and refuses a manually migrated non-empty schema without `_sqlx_migrations`. The current `panganusa_dev` was applied through the XAMPP client and has no SQLx checksum ledger; migration command therefore intentionally refuses to touch it. No migration runs on API startup. See [database integration](docs/database-integration.md) before creating a fresh DB or reconciling baseline.

## Checks

```sh
cargo fmt --all -- --check
cargo check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

The database integration test is opt-in and read-only:

```sh
TEST_DATABASE_URL='mysql://root@127.0.0.1:3306/panganusa_dev' cargo test --test database_tests
```

## Implemented surface

- `GET /api/v1/health` and `/health/live`
- `GET /api/v1/health/ready`
- JSON success/error envelopes, request IDs, structured logs, configured CORS, response security headers, request timeout, in-memory per-IP rate limiting.
- `POST /api/v1/auth/register`, `/auth/login`, `/auth/logout`; `GET /auth/me`; `PATCH /auth/profile`; `POST /auth/change-password`. Sessions are opaque random cookie values; only SHA-256 token hashes are stored. Cookies are HttpOnly, SameSite=Lax and Secure in production. Registration grants only the `public` role.
- `GET /api/v1/commodities`, `/commodities/{slug}`; administrator permission guarded `POST /commodities`, `PATCH /commodities/{id}`, and `DELETE /commodities/{id}` (soft deactivation).
- `GET /api/v1/regions`, `/markets`, `/market-levels`, `/units`, `/prices`, `/prices/history`, and `/price-chain`. Price reads expose only published, non-deleted observations and preserve DECIMAL values as strings; daily history and chain aggregates return average/minimum/maximum or sample counts.
- Community report submit/list/review routes. Approval creates a verified published observation, verification history, review record, and audit entry inside one transaction.
- Farmer profile, harvest, harvest status, and sales endpoints are ownership scoped to the authenticated farmer. Decimal quantities/prices remain decimal strings in responses; linked harvest and sale inputs are checked for ownership and compatible commodity/region/unit.
- Argon2id password hashing, centralized JSON errors, explicit CORS origins, request IDs, security headers, request timeout, and in-memory per-IP rate limiting.

The Next.js account forms are at `/login` and `/register`. Set `NEXT_PUBLIC_API_BASE_URL=http://127.0.0.1:8080` in the frontend `.env.local` if the API is hosted elsewhere. Browser requests use credentials for the session cookie. The price explorer reads `/api/v1/prices`; it never substitutes the earlier mock records when the API is unavailable.

Data-source administration, admin dashboard, and account/role administration endpoints are not yet implemented. The farmer API exists, but its dashboard frontend still needs to replace the demo module. The public price-chain page and community report form/list now use the API; other frontend modules still include illustrative/demo flows.

See `docs/` for architecture and operational details.
