-- Each step of a train's join with staging and when it began. The joins of trains 54 and 56
-- took 22 minutes each, and nothing recorded what they had waited for.
CREATE TABLE train_join_steps (
    seq INTEGER PRIMARY KEY,
    train INTEGER NOT NULL REFERENCES train_records(id),
    generation INTEGER NOT NULL,
    step TEXT NOT NULL,
    at TEXT NOT NULL
);
CREATE INDEX train_join_steps_by_train ON train_join_steps(train);
