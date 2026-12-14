-- What `ignite gate replay` needs for one confirmed product repair, kept when the repair is
-- recorded. The `results` cache it is computed from is pruned within days and
-- `check_run_days` within 35 days; these rows are kept for 60 days
-- (`replay_evidence::KEEP_DAYS`). `failed` is the exact first failure, `start` the end of the
-- window before it, `control` the stage that ran the failing check (`gate`, `candidate` or
-- `nightly`), and the `prior_` columns the check's stages and the CPU seconds of its family
-- through it in that window; `prior_gate` is null when the check had no runs there.
CREATE TABLE repair_evidence (
    close_seq INTEGER NOT NULL,
    check_name TEXT NOT NULL,
    source TEXT NOT NULL,
    ticket TEXT NOT NULL,
    at TEXT NOT NULL,
    episode TEXT NOT NULL,
    failed TEXT,
    start TEXT,
    control TEXT,
    prior_gate INTEGER,
    prior_candidate INTEGER,
    prior_seconds REAL,
    PRIMARY KEY (close_seq, check_name, source)
) WITHOUT ROWID;
CREATE INDEX repair_evidence_by_time ON repair_evidence (at);
CREATE INDEX repair_evidence_by_episode ON repair_evidence (episode, start);
