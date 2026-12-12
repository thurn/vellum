-- Schema version 33. The digest-forced checks that a change already passed in one of its own
-- gates, each with the digest it passed at. A later gate of the same change drops a check from
-- the forced set while its digest is still the one it passed at, so a rebase or a fix that
-- changes every check's input hash does not run the whole forced set again.
--
-- Additive: a new table.

CREATE TABLE gate_digest_passes (
    -- The ticket the gate lands, or else the change's own files, sorted, one per line.
    scope TEXT PRIMARY KEY,
    -- One line per check: the check's name, a tab, then its digest.
    checks TEXT NOT NULL,
    -- Milliseconds since the Unix epoch.
    at INTEGER NOT NULL
);
