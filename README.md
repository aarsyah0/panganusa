# PANGANUSA

Next.js frontend and Rust/Axum API for Indonesian food price transparency. Publicly displayed market data is an observation and can differ by grade, unit, region, market level, and observation time.

## Local development

1. Start the existing XAMPP MariaDB service and use the local development schema described in [`backend/docs/database-integration.md`](backend/docs/database-integration.md). Never run the migration command against a database that has not been reviewed; the migration tool refuses a manually created non-empty schema without SQLx migration history.
2. Configure `backend/.env` from `backend/.env.example`, using the actual XAMPP database name and credentials.
3. Start the backend from `backend/` with `cargo run`. Check `/api/v1/health/live` and `/api/v1/health/ready` on port 8080.
4. Set `NEXT_PUBLIC_API_BASE_URL=http://127.0.0.1:8080` in the frontend `.env.local` (see [`.env.example`](.env.example)). Use the same host spelling in browser and API URLs for the session cookie.
5. Run `npm run dev` and open <http://localhost:3000>.

The `/login`, `/register`, and `/harga-pangan` routes currently use the backend. Other feature modules are still in frontend demo mode and visibly retain illustrative data; the backend does not yet implement every business workflow.

## Validation

Frontend: `npm run lint`, `npx tsc --noEmit`, `npm run build`.

Backend, from `backend/`: `cargo fmt --all -- --check`, `cargo check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`.

API routes and implementation scope are documented in [`backend/README.md`](backend/README.md) and [`backend/docs/api-standards.md`](backend/docs/api-standards.md).
