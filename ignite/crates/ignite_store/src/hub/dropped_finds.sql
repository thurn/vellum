-- Exploration findings the hub filed no ticket for because the check passed when the machine
-- that found it played it again at a newer verified commit (see `findings::drop_find`). One row
-- per finding, so that the drops of a family can be counted by day.
CREATE TABLE dropped_finds (
    check_name TEXT NOT NULL,
    family TEXT NOT NULL,
    commit_sha TEXT NOT NULL,
    recheck_commit TEXT NOT NULL,
    machine TEXT NOT NULL,
    reason TEXT NOT NULL,
    dropped_at TEXT NOT NULL
);
CREATE INDEX dropped_finds_family ON dropped_finds(family, dropped_at);
