-- Shared role_assignments schema. Mirrors database/migrations/*_create_role_assignments_table.php.
-- Every port reads and writes this table, so one database can serve PHP, Rust and Go apps.
CREATE TABLE role_assignments (
    id             BIGINT PRIMARY KEY,           -- auto-increment
    user_id        BIGINT       NOT NULL,        -- FK users.id, cascade on delete
    role           VARCHAR(255) NOT NULL,        -- Role enum value
    scopeable_type VARCHAR(255) NULL,            -- NULL = unscoped
    scopeable_id   BIGINT       NULL,
    UNIQUE (user_id, role, scopeable_type, scopeable_id)
);
