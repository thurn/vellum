-- Earlier records and tickets have no attribution. Omitted columns stay null for old writers.
ALTER TABLE records ADD COLUMN operation_id TEXT;
ALTER TABLE records ADD COLUMN build_reason TEXT;
ALTER TABLE tickets ADD COLUMN acceptance_id TEXT;
ALTER TABLE tickets ADD COLUMN frozen_weight INTEGER;
