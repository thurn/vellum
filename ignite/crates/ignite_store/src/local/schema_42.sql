CREATE TABLE cli_hold_history (
    app TEXT NOT NULL,
    ended_at TEXT NOT NULL,
    since TEXT NOT NULL,
    reason TEXT NOT NULL,
    message TEXT NOT NULL,
    PRIMARY KEY (app, ended_at, since)
);
