-- Checks whose repair the hub refused as too wide for a release train past its deadline, so that
-- upkeep switches them off for that generation of the train.
CREATE TABLE train_refused_repairs (
    train INTEGER NOT NULL REFERENCES train_records(id),
    generation INTEGER NOT NULL,
    check_name TEXT NOT NULL,
    ticket TEXT NOT NULL,
    refused_at TEXT NOT NULL,
    PRIMARY KEY (train, generation, check_name)
);
