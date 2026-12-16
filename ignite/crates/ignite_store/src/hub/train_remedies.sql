-- Operator remedies for a stuck train (`ignite train relist` and `recut`), which replace hand
-- edits to this database. The generation is the one the remedy applied to.
CREATE TABLE train_remedies (
    seq INTEGER PRIMARY KEY,
    train INTEGER NOT NULL REFERENCES train_records(id),
    generation INTEGER NOT NULL,
    remedy_json TEXT NOT NULL
);
