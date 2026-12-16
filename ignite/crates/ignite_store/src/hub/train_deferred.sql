-- The listed checks a train generation deferred past its `[train] verify_minutes` budget: not
-- obligations, so they never hold the train, and they run after `master` moves. Counted beside
-- the obligations of each platform and each family.
ALTER TABLE train_evidence_counts ADD COLUMN deferred INTEGER NOT NULL DEFAULT 0;
ALTER TABLE train_family_verdicts ADD COLUMN deferred INTEGER NOT NULL DEFAULT 0;
