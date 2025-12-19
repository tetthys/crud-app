-- ============================================================
-- CRUD App Initial Schema (MySQL 8.4)
-- ============================================================

-- ----------------------------
-- users
-- ----------------------------
CREATE TABLE IF NOT EXISTS users (
    id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    username VARCHAR(190) NOT NULL,
    password_hash VARCHAR(255) NOT NULL,

    -- Optional display / audit fields
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
        ON UPDATE CURRENT_TIMESTAMP,

    PRIMARY KEY (id),
    UNIQUE KEY ux_users_username (username)
) ENGINE=InnoDB
  DEFAULT CHARSET=utf8mb4
  COLLATE=utf8mb4_unicode_ci;

-- ----------------------------
-- sessions
-- ----------------------------
CREATE TABLE IF NOT EXISTS sessions (
    sid CHAR(36) NOT NULL,               -- UUID v4 string
    user_id BIGINT UNSIGNED NOT NULL,

    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    expires_at TIMESTAMP NULL,

    PRIMARY KEY (sid),
    KEY ix_sessions_user_id (user_id),

    CONSTRAINT fk_sessions_user
        FOREIGN KEY (user_id)
        REFERENCES users (id)
        ON DELETE CASCADE
) ENGINE=InnoDB
  DEFAULT CHARSET=utf8mb4
  COLLATE=utf8mb4_unicode_ci;

-- ----------------------------
-- posts
-- ----------------------------
CREATE TABLE IF NOT EXISTS posts (
    id BIGINT UNSIGNED NOT NULL AUTO_INCREMENT,
    author_id BIGINT UNSIGNED NOT NULL,

    title VARCHAR(255) NOT NULL,
    body TEXT NOT NULL,

    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
        ON UPDATE CURRENT_TIMESTAMP,

    PRIMARY KEY (id),
    KEY ix_posts_author_id (author_id),
    KEY ix_posts_created_at (created_at),

    CONSTRAINT fk_posts_author
        FOREIGN KEY (author_id)
        REFERENCES users (id)
        ON DELETE CASCADE
) ENGINE=InnoDB
  DEFAULT CHARSET=utf8mb4
  COLLATE=utf8mb4_unicode_ci;

-- ============================================================
-- Optional seed data (POC only)
-- ============================================================

-- NOTE:
-- Password hash below is a placeholder.
-- In real code, generate with argon2/bcrypt and insert via Rust.
-- This is ONLY for quick local testing.

INSERT IGNORE INTO users (id, username, password_hash)
VALUES
    (1, 'admin', '$2b$12$admin_dummy_hash'),
    (2, 'user',  '$2b$12$user_dummy_hash');

-- ============================================================
-- End of schema
-- ============================================================
