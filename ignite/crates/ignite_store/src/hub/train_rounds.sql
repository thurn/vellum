CREATE TABLE train_rounds (
    train INTEGER NOT NULL REFERENCES train_records(id),
    generation INTEGER NOT NULL,
    platform TEXT NOT NULL,
    ended_at TEXT NOT NULL,
    outcome_json TEXT NOT NULL,
    PRIMARY KEY (train, generation, platform)
) WITHOUT ROWID;

-- Only an increase in accepted evidence creates a row. The latest timestamp
-- is the platform's last progress even after its hourly rate falls to zero.
CREATE TABLE train_verdict_gains (
    train INTEGER NOT NULL REFERENCES train_records(id),
    generation INTEGER NOT NULL,
    platform TEXT NOT NULL,
    at TEXT NOT NULL,
    gained INTEGER NOT NULL,
    PRIMARY KEY (train, generation, platform, at)
) WITHOUT ROWID;
