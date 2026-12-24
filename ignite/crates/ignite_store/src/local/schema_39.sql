-- The seconds a verb that runs in a process of its own has waited so far, by cause, so that a
-- restarted daemon adds to them instead of counting from zero.
CREATE TABLE verb_waits (
    handle TEXT NOT NULL,
    cause TEXT NOT NULL,
    seconds REAL NOT NULL,
    PRIMARY KEY (handle, cause)
) WITHOUT ROWID;
