-- The verbs each machine's last heartbeat reported running for a ticket, such as a `land`
-- whose session has stopped waiting on it. Each heartbeat replaces its machine's rows.
CREATE TABLE ticket_operations (
  machine TEXT NOT NULL,
  ticket TEXT NOT NULL,
  verb TEXT NOT NULL,
  started TEXT NOT NULL,
  PRIMARY KEY (machine, ticket, verb, started)
) WITHOUT ROWID;
CREATE INDEX ticket_operations_by_ticket ON ticket_operations (ticket);
