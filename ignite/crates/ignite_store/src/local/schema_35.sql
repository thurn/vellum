-- The checks a ticket's last landing gate refused it for, as failures the change caused, and
-- the commit that gate ran on. The ticket's next landing runs them alone first.
CREATE TABLE land_refusals (
    ticket TEXT PRIMARY KEY,
    checks TEXT NOT NULL,
    head TEXT NOT NULL,
    at INTEGER NOT NULL
);
