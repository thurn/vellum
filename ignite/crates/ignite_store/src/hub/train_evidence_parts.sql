-- The parts of a verifier's train evidence that the hub holds while it still lacks one (see
-- `train::upload`). `upload` is the SHA-256 of the whole text. A platform keeps the rows of one
-- upload at a time, and the rows go once the joined evidence has been handled.
CREATE TABLE train_evidence_parts (
    train INTEGER NOT NULL REFERENCES train_records(id),
    generation INTEGER NOT NULL,
    platform TEXT NOT NULL,
    upload TEXT NOT NULL,
    part INTEGER NOT NULL,
    count INTEGER NOT NULL,
    text TEXT NOT NULL,
    PRIMARY KEY (train, generation, platform, upload, part)
) WITHOUT ROWID;
