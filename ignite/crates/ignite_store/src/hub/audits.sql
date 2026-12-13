-- Balances and reservations survive a daemon restart. Only a completed command
-- measures CPU. Expired reservations may be retried without awarding a pass.
CREATE TABLE IF NOT EXISTS audit_balances (
    machine TEXT PRIMARY KEY, state TEXT NOT NULL, last_seen TEXT NOT NULL,
    overdue INTEGER NOT NULL DEFAULT 0
) WITHOUT ROWID;

CREATE TABLE IF NOT EXISTS audit_inventories (
    commit_sha TEXT PRIMARY KEY, selection TEXT
) WITHOUT ROWID;

CREATE TABLE IF NOT EXISTS audit_samples (
    id INTEGER PRIMARY KEY, commit_sha TEXT NOT NULL, family TEXT NOT NULL,
    platform TEXT NOT NULL, result_key TEXT NOT NULL, population INTEGER NOT NULL,
    draw INTEGER NOT NULL, completed INTEGER NOT NULL DEFAULT 0,
    UNIQUE(commit_sha, result_key)
);
CREATE INDEX IF NOT EXISTS audit_pending ON audit_samples (commit_sha, completed, draw);

CREATE TABLE IF NOT EXISTS audit_runs (
    id INTEGER PRIMARY KEY, machine TEXT NOT NULL, assigned_at TEXT NOT NULL,
    commit_sha TEXT NOT NULL, lane INTEGER NOT NULL, family TEXT NOT NULL,
    sample INTEGER, ticket TEXT, finished_at TEXT, cpu_s REAL, outcome TEXT, matrix_job TEXT
);
CREATE INDEX IF NOT EXISTS audit_recent ON audit_runs (family, assigned_at);
CREATE INDEX IF NOT EXISTS audit_leases ON audit_runs (machine, finished_at);
CREATE INDEX IF NOT EXISTS audit_claims ON audit_runs (sample, finished_at);

CREATE TABLE IF NOT EXISTS audit_nights (
    night TEXT NOT NULL, family TEXT NOT NULL, commit_sha TEXT NOT NULL,
    expires TEXT NOT NULL, ticket TEXT UNIQUE, limit_s REAL NOT NULL, spent_s REAL NOT NULL DEFAULT 0,
    matrix INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY(night, family)
) WITHOUT ROWID;

CREATE TABLE IF NOT EXISTS audit_discoveries (
    ticket TEXT NOT NULL, family TEXT NOT NULL, check_name TEXT NOT NULL,
    found_at TEXT NOT NULL, reproducer TEXT, confirmed_at TEXT, fixing_commit TEXT,
    PRIMARY KEY(ticket, check_name)
) WITHOUT ROWID;
