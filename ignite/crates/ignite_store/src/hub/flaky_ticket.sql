-- The ticket whose tree ran the command in which a check flaked, when a worker's own command or
-- the ticket's landing gate ran it. Upkeep reports such a flake to that ticket, not to the
-- check family's shared triage ticket. NULL for tip verification and older records.
ALTER TABLE flaky ADD COLUMN ticket TEXT;
