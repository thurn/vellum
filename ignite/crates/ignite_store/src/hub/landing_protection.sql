-- How many landings of a ticket ended in a rebase conflict (`landing_protection.rs`).
CREATE TABLE landing_conflicts (
    ticket TEXT PRIMARY KEY,
    lost INTEGER NOT NULL,
    last_at TEXT NOT NULL
) WITHOUT ROWID;
-- The landings that ask to be protected from such conflicts. The oldest one is protected.
CREATE TABLE protected_landings (
    ticket TEXT PRIMARY KEY,
    landing TEXT NOT NULL,                   -- when the landing began, which names it
    commit_sha TEXT NOT NULL,
    asked_at TEXT NOT NULL,
    seen_at TEXT NOT NULL,                   -- its last request
    began_at TEXT                            -- when its protection began, or null while it waits
) WITHOUT ROWID;
