-- breaking: replaces the trigger that refused every update, so an older build, which expects that
-- nothing in the mirror ever changes, does not open it.
-- A version stored as plain TEXT before the mirror compressed them may be replaced by the same JSON
-- as a zstd frame, once. Nothing else about a version ever changes. The daemon compresses them a
-- batch at a time, which needs little free disk, unlike rewriting the whole file: on 2026-12-29
-- plain versions were 14 GB of a 16.5 GB mirror on a machine whose disk was full.
DROP TRIGGER versions_are_never_changed;
CREATE TRIGGER versions_are_only_compressed BEFORE UPDATE ON versions
WHEN typeof(OLD.whole_json) != 'text' OR typeof(NEW.whole_json) != 'blob'
    OR NEW.id IS NOT OLD.id OR NEW.ticket IS NOT OLD.ticket
    OR NEW.received_at IS NOT OLD.received_at OR NEW.seq IS NOT OLD.seq
BEGIN
    SELECT RAISE(ABORT, 'the ticket mirror is append-only');
END;
