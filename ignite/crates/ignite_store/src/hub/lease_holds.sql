-- How long each landing held a lease, and how many passes it had lost when it took it.
-- `turn` is 1 when it held the lease through its recheck, not only for its push.
CREATE TABLE lease_holds (
  id INTEGER PRIMARY KEY, name TEXT NOT NULL, holder TEXT NOT NULL, machine TEXT NOT NULL,
  ticket TEXT, since TEXT NOT NULL, until TEXT NOT NULL,
  lost INTEGER NOT NULL, turn INTEGER NOT NULL
);
CREATE INDEX lease_holds_until ON lease_holds(until);
