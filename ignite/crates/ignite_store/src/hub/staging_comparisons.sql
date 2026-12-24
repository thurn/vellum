-- What a check did on a `staging` commit when a landing ran it there to tell its own failures
-- from older ones (`staging_comparisons.rs`). One row per check, commit and kind of machine.
CREATE TABLE staging_comparisons (
    check_name TEXT NOT NULL,
    place TEXT NOT NULL,                     -- cloud|fleet
    os TEXT NOT NULL,
    commit_sha TEXT NOT NULL,
    ticket TEXT NOT NULL,                    -- the landing that compares it
    began_at TEXT NOT NULL,
    verdict TEXT,                            -- a `ComparedCheck`, or null while it runs
    PRIMARY KEY (check_name, place, os, commit_sha)
) WITHOUT ROWID;
CREATE INDEX staging_comparisons_began ON staging_comparisons(began_at);
