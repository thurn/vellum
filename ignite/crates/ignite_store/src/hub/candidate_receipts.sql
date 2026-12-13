-- The last commit identifies a landing. Keep its first hub acceptance even if the
-- ticket reopens or a worker resends the same report after a daemon restart.
CREATE TABLE IF NOT EXISTS candidate_receipts (
    commit_sha TEXT PRIMARY KEY,
    accepted_at TEXT,
    urgent TEXT
) WITHOUT ROWID;
