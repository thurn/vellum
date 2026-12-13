-- One leased ticket carries a bounded set of adjacent companion claims.
-- Neither an idle CLI worker nor another assignment is created for a companion.
CREATE TABLE dispatch_slices (
    leader TEXT NOT NULL REFERENCES tickets(id) ON UPDATE CASCADE,
    member TEXT PRIMARY KEY REFERENCES tickets(id) ON UPDATE CASCADE,
    position INTEGER NOT NULL,
    files TEXT NOT NULL,
    UNIQUE(leader,position)
);
