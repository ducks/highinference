CREATE TABLE models (
    id TEXT PRIMARY KEY,
    repository TEXT NOT NULL UNIQUE,
    document TEXT NOT NULL CHECK(json_valid(document)),
    updated_at TEXT NOT NULL
);
CREATE TABLE snapshots (
    repository TEXT PRIMARY KEY,
    document TEXT NOT NULL CHECK(json_valid(document)),
    fetched_at TEXT NOT NULL
);
CREATE TABLE relationships (
    model_id TEXT NOT NULL REFERENCES models(id) ON DELETE CASCADE,
    parent_repository TEXT NOT NULL,
    kind TEXT NOT NULL,
    document TEXT NOT NULL CHECK(json_valid(document)),
    PRIMARY KEY(model_id, parent_repository, kind)
);
CREATE INDEX relationships_parent ON relationships(parent_repository);
CREATE TABLE fact_overrides (
    model_id TEXT NOT NULL REFERENCES models(id),
    field TEXT NOT NULL,
    document TEXT NOT NULL CHECK(json_valid(document)),
    PRIMARY KEY(model_id, field)
);
CREATE TABLE sync_state (
    repository TEXT PRIMARY KEY,
    checked_at TEXT NOT NULL,
    last_error TEXT
);
