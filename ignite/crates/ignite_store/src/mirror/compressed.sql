-- breaking: `versions.whole_json` holds zstd frames, which an older build cannot read.
-- A version added from here on is the ticket's JSON as one zstd frame, stored as a BLOB. The
-- versions added before stay as they are, as TEXT, since rewriting them would need as much free
-- disk again as the mirror takes. A reader tells the two apart by the value's type. A ticket's
-- JSON holds all its comments and history, so a mirror of plain JSON grew by the whole ticket at
-- each comment: one ticket with 2,098 comments took 23 GiB and filled a machine's disk.
CREATE TRIGGER new_versions_are_compressed BEFORE INSERT ON versions
WHEN typeof(NEW.whole_json) != 'blob'
BEGIN
    SELECT RAISE(ABORT, 'a new version in the ticket mirror is compressed');
END;
