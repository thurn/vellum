-- When each platform's verifier last posted a part of its verdicts while a round ran (see
-- `train::partial`). One row per platform and generation, holding the latest post.
CREATE TABLE train_partial_posts (
    train INTEGER NOT NULL REFERENCES train_records(id),
    generation INTEGER NOT NULL,
    platform TEXT NOT NULL,
    at TEXT NOT NULL,
    PRIMARY KEY (train, generation, platform)
) WITHOUT ROWID;
