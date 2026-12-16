-- Each phase a train entered and when. A new generation that keeps the phase (a repair, an
-- undo or a change in the required checks) adds a row too, so the log also dates generations.
CREATE TABLE train_phases (
    train INTEGER NOT NULL REFERENCES train_records(id),
    generation INTEGER NOT NULL,
    phase TEXT NOT NULL,
    at TEXT NOT NULL,
    PRIMARY KEY (train, generation, phase, at)
) WITHOUT ROWID;

-- Every verification round. `train_rounds` keeps only the last one for each platform and
-- generation, which is what the status needs; this keeps all of them for the dashboard.
CREATE TABLE train_round_log (
    train INTEGER NOT NULL REFERENCES train_records(id),
    generation INTEGER NOT NULL,
    platform TEXT NOT NULL,
    ended_at TEXT NOT NULL,
    outcome_json TEXT NOT NULL,
    PRIMARY KEY (train, generation, platform, ended_at)
) WITHOUT ROWID;

-- A summary of each platform's evidence, written with it. The evidence lists every required
-- check (hundreds of thousands, over 100 MB of JSON), too large to read for a page.
CREATE TABLE train_evidence_counts (
    train INTEGER NOT NULL REFERENCES train_records(id),
    generation INTEGER NOT NULL,
    platform TEXT NOT NULL,
    head TEXT NOT NULL,
    listing_complete INTEGER NOT NULL,
    required INTEGER NOT NULL,
    passed INTEGER NOT NULL,
    failed_json TEXT NOT NULL,
    PRIMARY KEY (train, generation, platform)
) WITHOUT ROWID;

-- The same evidence counted by check family, with a few of the family's checks that have no
-- verdict yet.
CREATE TABLE train_family_verdicts (
    train INTEGER NOT NULL REFERENCES train_records(id),
    generation INTEGER NOT NULL,
    platform TEXT NOT NULL,
    family TEXT NOT NULL,
    required INTEGER NOT NULL,
    passed INTEGER NOT NULL,
    failed INTEGER NOT NULL,
    missing_json TEXT NOT NULL,
    PRIMARY KEY (train, generation, platform, family)
) WITHOUT ROWID;
