-- Checks that failed in a cloud session's container at a `staging` commit and passed when a
-- fleet machine ran them at the same commit with the same inputs, so the failure came from the
-- container rather than the change (`container_failures.rs`). One row per check and commit for
-- each ticket.
CREATE TABLE container_failures (
    ticket TEXT NOT NULL,
    check_name TEXT NOT NULL,
    commit_sha TEXT NOT NULL,
    session TEXT NOT NULL,
    at TEXT NOT NULL,
    PRIMARY KEY (ticket, check_name, commit_sha)
) WITHOUT ROWID;
