CREATE TABLE gate_failures (
    snapshot TEXT PRIMARY KEY,
    summary TEXT NOT NULL,
    at INTEGER NOT NULL
);
