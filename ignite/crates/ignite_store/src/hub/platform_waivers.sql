-- Keep the original authority and missing evidence even when the grant expires.
CREATE TABLE platform_waivers (
    id INTEGER PRIMARY KEY,
    platform TEXT NOT NULL,
    scope TEXT NOT NULL,
    grant_json TEXT NOT NULL,
    granted_at TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    cleared_at TEXT,
    cleared_by TEXT
);
CREATE INDEX outstanding_waivers ON platform_waivers(expires_at) WHERE cleared_at IS NULL;

-- An authorization is consumed only when a push actually succeeds.
CREATE TABLE waiver_confirmations (
    id INTEGER PRIMARY KEY,
    prefix_sha TEXT NOT NULL,
    machine TEXT NOT NULL,
    evidence TEXT NOT NULL,
    confirmed_at TEXT NOT NULL
);
CREATE TABLE waived_promotions (
    prefix_sha TEXT PRIMARY KEY,
    confirmation INTEGER NOT NULL REFERENCES waiver_confirmations(id)
);
