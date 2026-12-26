-- A hub wait can end long before the command does. Preserve its intervals across a restart.
ALTER TABLE verb_waits ADD COLUMN intervals TEXT;
