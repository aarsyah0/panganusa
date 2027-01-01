CREATE TABLE auth_sessions (
 id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
 user_id BIGINT UNSIGNED NOT NULL,
 token_hash CHAR(64) NOT NULL,
 expires_at DATETIME(6) NOT NULL,
 revoked_at DATETIME(6) NULL,
 created_at DATETIME(6) NOT NULL DEFAULT CURRENT_TIMESTAMP(6),
 last_used_at DATETIME(6) NULL,
 PRIMARY KEY (id),
 UNIQUE KEY uq_auth_sessions_token_hash (token_hash),
 KEY ix_auth_sessions_user_expiry (user_id, expires_at),
 KEY ix_auth_sessions_expiry (expires_at),
 CONSTRAINT fk_auth_sessions_user FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
