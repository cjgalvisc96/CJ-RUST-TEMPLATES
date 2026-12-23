-- The schema the application expects. Edit this file, then generate the migration that gets
-- there with `task atlas:diff NAME=what_changed`.
-- Every table carries the same base columns: a prefixed id, timestamps and soft delete.

CREATE TABLE dummies (
    id          varchar(64)  PRIMARY KEY,
    name        varchar(200) NOT NULL,
    description text         NOT NULL,
    created_at  timestamptz  NOT NULL DEFAULT now(),
    updated_at  timestamptz  NOT NULL DEFAULT now(),
    deleted_at  timestamptz
);
-- Listings read live rows, oldest first.
CREATE INDEX ix_dummies_live ON dummies (created_at, id) WHERE deleted_at IS NULL;
