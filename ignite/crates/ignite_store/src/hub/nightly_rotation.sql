-- A candidate can postpone only these exact keys. Promotion turns the
-- selection into a job at the verified master, never at a moving tip.
CREATE TABLE nightly_rotation (
    prefix TEXT NOT NULL,
    family TEXT NOT NULL,
    platform TEXT NOT NULL,
    keys_json TEXT NOT NULL,
    promoted_at TEXT,
    PRIMARY KEY (prefix, family, platform)
);
CREATE INDEX nightly_promoted ON nightly_rotation(family, platform, promoted_at DESC);

CREATE INDEX check_failures_by_day ON check_run_days(day, check_name) WHERE failures > 0;

CREATE TABLE harness_advisories (
    prefix TEXT NOT NULL,
    platform TEXT NOT NULL,
    attempt INTEGER NOT NULL,
    key_json TEXT NOT NULL,
    detail TEXT NOT NULL,
    at TEXT NOT NULL,
    PRIMARY KEY(prefix,platform,attempt,key_json)
);
