-- One leased ticket carries a bounded set of adjacent companion claims.
-- Neither an idle CLI worker nor another assignment is created for a companion.
CREATE TABLE dispatch_slices (
    leader TEXT NOT NULL REFERENCES tickets(id) ON UPDATE CASCADE,
    member TEXT PRIMARY KEY REFERENCES tickets(id) ON UPDATE CASCADE,
    position INTEGER NOT NULL,
    files TEXT NOT NULL,
    UNIQUE(leader,position)
);

-- A branch is usable only by the same session, machine and tree that
-- claimed the parent. The original commit survives replays at newer tips.
CREATE TABLE dispatch_stacks (
    parent TEXT PRIMARY KEY REFERENCES tickets(id) ON UPDATE CASCADE,
    child TEXT NOT NULL REFERENCES tickets(id) ON UPDATE CASCADE,
    machine TEXT NOT NULL,
    session TEXT NOT NULL,
    tree TEXT NOT NULL,
    original TEXT NOT NULL,
    started TEXT NOT NULL,
    ended TEXT,
    ready INTEGER NOT NULL DEFAULT 0,
    paused INTEGER NOT NULL DEFAULT 0,
    published TEXT,
    discarded_cpu_s REAL NOT NULL DEFAULT 0,
    wait_saved_s REAL NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX dispatch_stack_child ON dispatch_stacks(child) WHERE published IS NULL;
CREATE INDEX dispatch_stack_activity ON dispatch_stacks(started);

CREATE UNIQUE INDEX dispatch_stack_worker ON dispatch_stacks(machine,session) WHERE published IS NULL;

-- A bundle's primary receipt names its first commit. A successor needs
-- the final commit and confirmation of every individual receipt.
CREATE TABLE dispatch_stack_parts (
  parent TEXT NOT NULL REFERENCES tickets(id) ON UPDATE CASCADE,
  member TEXT NOT NULL REFERENCES tickets(id) ON UPDATE CASCADE,
  landed TEXT NOT NULL,
  PRIMARY KEY(parent,member)
) WITHOUT ROWID;

-- Keep the bounded history independent of the claim. A release may
-- abandon a paused successor after it has already spent CPU.
CREATE TABLE dispatch_stack_costs (
  id INTEGER PRIMARY KEY,
  parent TEXT NOT NULL REFERENCES tickets(id) ON UPDATE CASCADE,
  child TEXT NOT NULL REFERENCES tickets(id) ON UPDATE CASCADE,
  machine TEXT NOT NULL,
  session TEXT NOT NULL,
  tree TEXT NOT NULL,
  started TEXT NOT NULL,
  ended TEXT NOT NULL,
  failed INTEGER NOT NULL,
  cpu_s REAL NOT NULL,
  wait_saved_s REAL NOT NULL
);
