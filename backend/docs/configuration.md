# Configuration

Copy `.env.example` to `.env` and edit local values. The detected XAMPP server accepts `root` over TCP without a password at present, but the project does not infer or log credentials; use the credential configured on your machine. To include a password, URL-encode reserved URL characters.

- `APP_NAME`, `APP_ENV`, `APP_HOST`, `APP_PORT`: identity and bind settings.
- `DATABASE_URL`: `mysql://user[:password]@127.0.0.1:3306/panganusa_dev`.
- `DATABASE_MAX_CONNECTIONS`, `DATABASE_ACQUIRE_TIMEOUT`, `DATABASE_CONNECT_TIMEOUT`: pool bounds and timeouts.
- `REQUEST_TIMEOUT_SECONDS`: global HTTP request deadline.
- `RATE_LIMIT_REQUESTS`, `RATE_LIMIT_WINDOW_SECONDS`: in-memory per peer IP cap.
- `CORS_ALLOWED_ORIGINS`: comma-separated explicit origins; wildcard is rejected.
- `RUST_LOG`: tracing filter.

Errors identify the setting name and validation problem, never print the database URL. Pool failures at startup return a generic actionable message.
