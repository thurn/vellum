-- Each listing text as one zstd frame, under the SHA-256 of the text. A frame is about a fortieth
-- of its text, which `listing_texts` held uncompressed. The frames have a table of their own so
-- that an older build, which reads `listing_texts` only, finds no text and has the listing made
-- again instead of failing on a frame. Upkeep moves the texts stored before into this table.
CREATE TABLE listing_frames (
    digest TEXT PRIMARY KEY,
    frame BLOB NOT NULL
);
-- The digest of every text stored either way.
CREATE VIEW listing_digests AS
    SELECT digest FROM listing_texts
    UNION ALL
    SELECT digest FROM listing_frames;
