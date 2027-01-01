# Mac + XAMPP development guide

1. Confirm Rust stable: `rustc --version` and `cargo --version`.
2. Open XAMPP Manager and start MySQL Database. Do not start another DB service.
3. Verify server: `/Applications/XAMPP/xamppfiles/bin/mysql -u root -h 127.0.0.1 -P 3306 -e "SELECT VERSION(), @@port;"`. Add interactive `-p` if root has a password.
4. Confirm `panganusa_dev` and its schema; do not use a production/unknown database.
5. From `backend/`, copy `.env.example` to `.env`, then set credentials and `DATABASE_URL`.
6. Existing `panganusa_dev` is manually migrated. **Do not run** `cargo run --bin migrate` on it; the guard refuses missing SQLx history. Fresh empty dev DBs can use that explicit command.
7. Run API: `cargo run`.
8. Check `curl http://127.0.0.1:8080/api/v1/health/live` and `/ready`.
9. Run tests listed in [testing.md](testing.md). For DB test provide `TEST_DATABASE_URL` for a dedicated dev/test DB.
10. Stop with Ctrl-C; graceful shutdown closes the pool.

If XAMPP service is stopped, use its Manager → Manage Servers → MySQL Database → Start. The app does not alter XAMPP configuration.
