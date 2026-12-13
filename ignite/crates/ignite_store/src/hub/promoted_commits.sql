-- The first successful master promotion containing each commit. A landing timestamp
-- alone cannot establish inclusion when the verifier promotes an earlier ancestor.
CREATE TABLE IF NOT EXISTS promoted_commits (
    commit_sha TEXT PRIMARY KEY,
    prefix_sha TEXT NOT NULL,
    promoted_at TEXT NOT NULL,
    product INTEGER                      -- null when the change could not be classified
) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS promoted_commits_at ON promoted_commits(promoted_at);
