# Testing

`cargo fmt --all -- --check`, `cargo check`, and Clippy with `-D warnings` are required. `cargo test` covers config validation, error mapping, JSON envelope, liveness/readiness behavior, page limit, Argon2 hash verification, and health route rate-limit exemption. `tests/database_tests.rs` is opt-in via `TEST_DATABASE_URL`; it performs only `SELECT 1` against an explicitly provided test/dev URL. It never inserts or deletes data. No destructive DB tests are provided.
