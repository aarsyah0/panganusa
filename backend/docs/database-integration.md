# Database integration and migration safety

Verified target: XAMPP MariaDB 10.4.28, host `127.0.0.1`, port `3306`, database `panganusa_dev`. The XAMPP CLI and SQLx test both connected successfully. The backend startup/readiness probe also passed. Credentials are intentionally not recorded here. SQLx uses feature `mysql`, which speaks the compatible MySQL protocol. The API opens a pool and verifies `SELECT 1`; it does not apply migrations.

Phase 2 and follow-up migration files are at `../database/migrations`. `cargo run --bin migrate` embeds these files and checks the target schema before executing. It refuses when non-empty tables exist without `_sqlx_migrations`, so it cannot safely replay the manually applied Phase 2 schema. That guard is intentional. The manually applied schema had 28 tables. Migrations 011–012 were then applied additively with the XAMPP client: `auth_sessions`, API permissions, role grants, and the `community-submitted` source are present. The database now has 29 tables and still has no `_sqlx_migrations` ledger. Do not run SQLx migrate against this database or fabricate a ledger; a checksum-accurate baseline procedure is still required before future SQLx migrations.

Current data audit: reference commodities and market-level/unit rows exist, but `regions`, `markets`, and `price_observations` each contain zero rows. No Indonesian administrative region records or current prices were fabricated. As a result, public price and chain endpoints return empty datasets and the report form has no region choices until an authoritative region/market dataset and actual observations are loaded through a reviewed process.

For a fresh, empty **development-only** database, create it explicitly in XAMPP, set `DATABASE_URL`, then run:

```sh
cargo run --bin migrate
# Review and run database/seeds/reference_data.sql if reference rows are absent.
```

Check with `cargo run --bin migrate` again; SQLx reports it is current. Do not run the schema snapshot alongside migrations. To create a later migration, add a new unique, ordered SQL file under `../database/migrations/`, review foreign-key dependency and MariaDB compatibility, then apply through the explicit command on an empty/SQLx-tracked dev DB. Production runs migrations only in an explicitly approved deployment job.

To adopt the existing manually migrated `panganusa_dev`, first create a reviewed baseline procedure that verifies every expected object and writes SQLx's exact migration versions, descriptions, checksums and success rows. Do not fake checksums. Until then, keep this DB manually managed and do not run the SQLx migration binary against it. Do not drop/reset the database.

No schema query macros are used. `DECIMAL` application models should use `rust_decimal::Decimal`, and `DATETIME(6)` should be mapped to a UTC-contract `NaiveDateTime`; do not coerce money to `f64`.

Use the credentials configured in XAMPP; do not infer whether the root account has a password from this document. Update ignored `.env` locally if credentials change. The backend never includes the URL in logs.
