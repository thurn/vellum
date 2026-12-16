-- Checks that upkeep switched off at the end of a train's repair window because no landing
-- could be attributed to their failure and their record has no product catch. The generation
-- is the one whose evidence held the failure.
CREATE TABLE train_switch_offs (
    seq INTEGER PRIMARY KEY,
    train INTEGER NOT NULL REFERENCES train_records(id),
    generation INTEGER NOT NULL,
    entry_json TEXT NOT NULL
);
