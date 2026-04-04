-- Add migration script here
CREATE TABLE subscriptions
(
    id            uuid        NOT NULL,
    PRIMARY KEY (id),
    email         TEXT        NOT NULL UNIQUE,
    name          TEXT        NOT NULL,
    subscribed_at timestamptz NOT NULL
);

-- 1. cargo install sqlx-cli
-- 2. export DATABASE_URL=postgres://${DB_USER}:${DB_PASSWORD}@localhost:${DB_PORT}/${DB_NAME}
-- 3. sqlx database create
-- 4. sqlx migrate add create_subscriptions_table. 此时项目中会多一个migrations目录，并在其中包含一个sql文件。
-- 5. sqlx migrate run
-- 6. cargo sqlx prepare 生成.sqlx