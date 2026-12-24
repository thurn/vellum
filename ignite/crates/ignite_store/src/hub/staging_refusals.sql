-- The landings refused for a check that had passed on `staging` before, without running it there
-- (`staging_comparisons.rs`). The ticket's next landing runs it there and deletes the row.
CREATE TABLE staging_refusals (
    check_name TEXT NOT NULL,
    ticket TEXT NOT NULL,
    at TEXT NOT NULL,
    PRIMARY KEY (check_name, ticket)
) WITHOUT ROWID;
