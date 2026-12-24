-- The keys a platform's listing deferred at one generation (`Evidence::deferred`), kept apart
-- from the rest of its evidence. They are hundreds of thousands of keys, over 99% of a
-- generation's evidence, and only a few readers want them, while most requests read the rest.
CREATE TABLE train_deferred (
    train INTEGER NOT NULL REFERENCES train_records(id),
    generation INTEGER NOT NULL,
    platform TEXT NOT NULL,
    keys_json TEXT NOT NULL,
    PRIMARY KEY (train, generation, platform)
) WITHOUT ROWID;

-- Each request for work reads what the asking machine landed before.
CREATE INDEX tickets_machine_landed ON tickets(machine) WHERE landed_at IS NOT NULL;
