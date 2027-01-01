# Error handling

`AppError` centralizes SQLx and service failures. DB errors are logged internally and mapped to a generic 503 body; no SQL, URL, stack trace or file path is returned. Rate limiting returns 429. Keep new validation errors explicit and map them to 400/422/404/409 as appropriate rather than turning every condition into 500.
