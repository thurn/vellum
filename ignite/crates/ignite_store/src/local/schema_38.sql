-- This lease's ticket is a request to verify a staging failure, which may hold one build slot past
-- the configured ones.
ALTER TABLE trees ADD COLUMN verifies_staging INTEGER NOT NULL DEFAULT 0;
