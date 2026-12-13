-- Hubs that predate gate attribution only understand regression and flaky sources.
CREATE TABLE IF NOT EXISTS gate_fix_outcomes (
    close_seq INTEGER NOT NULL,
    check_name TEXT NOT NULL,
    ticket TEXT NOT NULL,
    at TEXT NOT NULL,
    outcome TEXT NOT NULL CHECK (outcome IN ('product', 'test-only', 'harness', 'none')),
    source TEXT NOT NULL CHECK (source = 'gate'),
    first_bad TEXT,
    fixing_commit TEXT,
    failure_output TEXT,
    remedy_ticket TEXT,
    PRIMARY KEY (close_seq, check_name, source)
) WITHOUT ROWID;
CREATE INDEX gate_fix_outcomes_by_check ON gate_fix_outcomes (check_name, at);
CREATE INDEX gate_fix_outcomes_by_time ON gate_fix_outcomes (at);
CREATE INDEX gate_fix_outcomes_by_ticket ON gate_fix_outcomes (ticket);

-- A rolled-back hub may still write gate fixes to the original table. An empty
-- partial index lets a normal open skip the write transaction.
CREATE INDEX gate_fixes_to_move ON check_fix_outcomes (close_seq, check_name) WHERE source = 'gate';

CREATE VIEW check_fix_history AS
    SELECT close_seq, check_name, ticket, at, outcome, source, first_bad, fixing_commit,
           failure_output, remedy_ticket
      FROM check_fix_outcomes
    UNION ALL
    SELECT close_seq, check_name, ticket, at, outcome, source, first_bad, fixing_commit,
           failure_output, remedy_ticket
      FROM gate_fix_outcomes g
     WHERE NOT EXISTS (
        SELECT 1 FROM check_fix_outcomes o
         WHERE o.close_seq = g.close_seq AND o.check_name = g.check_name AND o.source = 'gate'
     );
