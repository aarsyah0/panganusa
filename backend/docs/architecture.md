# Architecture

Request path: HTTP → Axum router (`/api/v1`) → request-ID/security policy middleware → handler → service → repository → SQLx pool → XAMPP MariaDB. `AppState` is cloned cheaply and shares one `MySqlPool` and one rate-limit state.

- `config`: env loading and validation.
- `database`: pool construction and connectivity primitives.
- `routes` and `handlers`: health, auth, commodity, public region/market/price HTTP registration and serialization.
- `services`: session/password workflows and readiness orchestration.
- `repositories`: SQL persistence boundary for auth, commodities, public data, and health.
- `models`: public response DTOs.
- `middleware`: request ID, structured request logging, security headers and in-memory limiter.
- `security`: Argon2 hash/verify primitives used by the session service.
- `bin/migrate`: guarded explicit migration command using SQLx's MySQL driver.

SQLx `mysql` driver is used for MariaDB protocol compatibility. The project migration set uses `utf8mb4_unicode_ci`, CHECK constraints, generated stored totals, JSON columns, and DATETIME(6). No query macro is used, so backend compilation does not require a live DB or `DATABASE_URL`. API startup still requires a reachable configured database. Price-chain, farmer-owned profile/harvest/sales, and community report/review workflows are implemented. Data-source and general administrative workflows remain outstanding.
