-- The portable batches of a train generation, which any canonical host or `[train] helpers`
-- machine may lease (see `train::portable`). A batch is numbered as its owner's round cuts the
-- family. `machine` and `expires_at` hold the current lease, and `done_at` is set once its
-- holder has run it. Only the active generation keeps rows.
CREATE TABLE train_portable_batches (
    train INTEGER NOT NULL REFERENCES train_records(id),
    generation INTEGER NOT NULL,
    family TEXT NOT NULL,
    batch INTEGER NOT NULL,
    rank INTEGER NOT NULL,
    checks_json TEXT NOT NULL,
    machine TEXT,
    expires_at TEXT,
    done_at TEXT,
    PRIMARY KEY (train, generation, family, batch)
) WITHOUT ROWID;
