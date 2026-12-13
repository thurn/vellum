-- Legacy records identify the product alone. They remain unattributed.
ALTER TABLE records ADD COLUMN build_for TEXT;
CREATE INDEX candidate_off_at ON check_state_changes(at,check_name)
    WHERE state='off' AND actor='candidate';

-- A successful full sweep confirms continuing rotation. A failure or a
-- break in coverage starts a new observation window.
CREATE TABLE nightly_streak (
    check_name TEXT PRIMARY KEY,
    first_pass TEXT NOT NULL,
    last_pass TEXT NOT NULL
) WITHOUT ROWID;
CREATE INDEX nightly_streak_window ON nightly_streak(first_pass,last_pass);
CREATE TABLE deletion_batch (
    ticket TEXT NOT NULL,
    check_name TEXT NOT NULL,
    reason TEXT NOT NULL,
    settled TEXT,
    asked TEXT,
    PRIMARY KEY(ticket, check_name)
) WITHOUT ROWID;
CREATE INDEX pending_deletion ON deletion_batch(check_name) WHERE settled IS NULL;
CREATE TABLE retired_identity (
    check_name TEXT NOT NULL,
    identity TEXT NOT NULL,
    PRIMARY KEY(check_name,identity)
) WITHOUT ROWID;
CREATE INDEX returned_check ON retired_identity(identity);

-- Each row points to an audited decision, including explicit project renames.
CREATE TABLE retired_names (
    check_name TEXT PRIMARY KEY,
    original TEXT NOT NULL
) WITHOUT ROWID;
CREATE INDEX retired_original ON retired_names(original);
INSERT INTO retired_names(check_name,original)
 SELECT DISTINCT r.check_name,r.check_name FROM check_retirements r
 WHERE r.evidence='verified-tip' OR EXISTS (
   SELECT 1 FROM check_state_changes s WHERE s.check_name=r.check_name AND s.at>=r.at
     AND s.actor='ignite-upkeep' AND s.ticket=r.ticket AND s.state='on'
     AND s.note LIKE 'deletion confirmed by a verified tip%');
