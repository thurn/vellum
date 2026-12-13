-- The hub keeps a single live diagnosis per oldest unpromoted landing.
-- Details include the exact candidate, failing inputs, deadline and timeline.
CREATE TABLE IF NOT EXISTS incidents (
    oldest_outstanding_landing TEXT NOT NULL,
    failure_signature TEXT NOT NULL,
    state TEXT NOT NULL,
    owner TEXT,
    last_evidence_at TEXT NOT NULL,
    empty_rounds INTEGER NOT NULL,
    details TEXT NOT NULL,
    PRIMARY KEY (oldest_outstanding_landing, failure_signature)
) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS incidents_state ON incidents(state);
