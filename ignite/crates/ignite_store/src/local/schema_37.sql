-- The pass a landing gated on the exact tip last lost to a moved tip, by ticket.
CREATE TABLE land_lost_passes (
    ticket TEXT PRIMARY KEY,
    lost INTEGER NOT NULL,
    seconds REAL NOT NULL,
    at INTEGER NOT NULL
);
