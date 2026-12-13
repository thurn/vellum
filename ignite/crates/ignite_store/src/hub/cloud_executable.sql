-- Old containers omit the version. Retain only the last report for a work token.
ALTER TABLE cloud_tokens ADD COLUMN executable_commit TEXT;
