-- Older daemons still read and write listings. Leave their rows in place and store
-- new keys separately so a downgrade never reads a digest as a listing.
CREATE TABLE listing_texts (
    digest TEXT PRIMARY KEY,
    listing TEXT NOT NULL
);

CREATE TABLE listing_keys (
    family TEXT NOT NULL,
    hash TEXT NOT NULL,
    digest TEXT NOT NULL,
    at TEXT NOT NULL,
    PRIMARY KEY (family, hash)
);
CREATE INDEX listing_keys_by_digest ON listing_keys (digest);
CREATE INDEX listing_keys_by_age ON listing_keys (family, at);

-- Order only the keys. Sorting the listings themselves can copy megabytes per key.
CREATE VIEW listing_entries AS
    SELECT family, hash, at, rowid AS seq, NULL AS digest FROM listings
    UNION ALL
    SELECT family, hash, at, rowid, digest FROM listing_keys;

CREATE VIEW listing_age AS
    SELECT family, at, seq, digest IS NULL AS legacy,
           row_number() OVER (PARTITION BY family ORDER BY at DESC, seq DESC) AS newest
    FROM listing_entries;
