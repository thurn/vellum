-- Each generation a train started after its cut, and why: a repair, an exclusion, a revert, an
-- operator's recut, a publication that changed what a train needs, or a landing's displaced
-- catches. Release train 7 restarted verification on an unchanged head and nothing recorded why.
CREATE TABLE train_generations (
    train INTEGER NOT NULL REFERENCES train_records(id),
    generation INTEGER NOT NULL,
    at TEXT NOT NULL,
    cause TEXT NOT NULL,
    PRIMARY KEY (train, generation)
) WITHOUT ROWID;
