-- breaking: replaces the trigger that refused every delete, so an older build, which expects that
-- nothing in the mirror is ever deleted, does not open it.
-- A version may be deleted once its ticket has a newer one, so that the mirror can drop old
-- versions. A ticket's newest version is still never removed, and no version is ever changed.
DROP TRIGGER versions_are_never_removed;
CREATE TRIGGER newest_versions_are_never_removed BEFORE DELETE ON versions
WHEN NOT EXISTS (SELECT 1 FROM versions WHERE ticket = OLD.ticket AND id > OLD.id)
BEGIN
    SELECT RAISE(ABORT, 'the ticket mirror keeps the newest version of every ticket');
END;
