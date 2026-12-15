-- A repair belongs to a train and a cause. Only its claim target follows the
-- head. Old evidence stays available after the train ships.
CREATE TABLE train_repairs (
    train INTEGER NOT NULL REFERENCES train_records(id),
    cause TEXT NOT NULL,
    -- Renumbering rewrites this row before it gives the ticket its new ID.
    ticket TEXT NOT NULL UNIQUE REFERENCES tickets(id) DEFERRABLE INITIALLY DEFERRED,
    repair_json TEXT NOT NULL,
    PRIMARY KEY (train, cause)
) WITHOUT ROWID;
