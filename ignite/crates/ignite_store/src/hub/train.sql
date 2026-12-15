-- The hub retains completed cuts so that a deferred landing still has its
-- original membership, ticket acceptance IDs and verification history.
CREATE TABLE train_records (
    id INTEGER PRIMARY KEY,
    record_json TEXT NOT NULL,
    pending_boundary TEXT,
    rollback_json TEXT
);
CREATE UNIQUE INDEX train_active ON train_records ((1))
    WHERE json_extract(record_json, '$.phase') <> 'complete';

CREATE TABLE train_groups (
    train INTEGER NOT NULL REFERENCES train_records(id),
    position INTEGER NOT NULL,
    receipt TEXT NOT NULL,
    group_json TEXT NOT NULL,
    PRIMARY KEY (train, position),
    UNIQUE (train, receipt)
) WITHOUT ROWID;

-- A lease serial must never be reused, even after every lease is retired.
CREATE TABLE train_leases (
    serial INTEGER PRIMARY KEY AUTOINCREMENT,
    train INTEGER NOT NULL REFERENCES train_records(id),
    generation INTEGER NOT NULL,
    operation TEXT NOT NULL,
    writer TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    UNIQUE (train, generation, operation)
);

-- The serialized operation includes the source receipt or repair SHA.
-- Until the remote result is known, no other push can supersede this intent.
CREATE TABLE train_effects (
    train INTEGER NOT NULL REFERENCES train_records(id),
    generation INTEGER NOT NULL,
    operation TEXT NOT NULL,
    effect_json TEXT NOT NULL,
    PRIMARY KEY (train, generation, operation)
) WITHOUT ROWID;
CREATE UNIQUE INDEX train_unfinished ON train_effects (train)
    WHERE json_extract(effect_json, '$.finalized_at') IS NULL;

CREATE TABLE train_evidence (
    train INTEGER NOT NULL REFERENCES train_records(id),
    generation INTEGER NOT NULL,
    platform TEXT NOT NULL,
    evidence_json TEXT NOT NULL,
    PRIMARY KEY (train, generation, platform)
) WITHOUT ROWID;

CREATE TABLE train_dispositions (
    train INTEGER NOT NULL REFERENCES train_records(id),
    source TEXT NOT NULL,
    excluded INTEGER NOT NULL,
    disposition_json TEXT NOT NULL,
    PRIMARY KEY (train, source)
) WITHOUT ROWID;
CREATE INDEX train_dispositions_source ON train_dispositions (source, train);
