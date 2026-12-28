//! The hub's shared database. Each submodule owns the queries over its tables.

pub mod action_runs;
pub mod attachments;
pub mod batch;
pub mod build_names;
pub mod build_report;
pub mod capacity;
pub mod capital_ids;
pub mod check_renames;
pub mod check_run_days;
pub mod check_state;
pub mod checks;
pub mod cloud_launches;
pub mod cloud_tokens;
pub mod container_failures;
pub mod replay;
pub mod replay_evidence;
pub use crate::compaction;
pub mod audits;
pub mod candidate_round;
pub mod cycles;
pub mod edges;
pub mod efficiency;
pub mod emergency;
pub mod epic_queues;
pub mod feed;
pub mod filer_deps;
pub mod findings;
pub mod fix_outcomes;
pub mod flaky_triage;
pub mod fleet;
pub mod fleet_settings;
pub mod fleet_toolchains;
pub mod incidents;
mod landed;
pub mod landing_protection;
#[cfg(test)]
mod landing_recovery_tests;
pub mod leases;
pub mod listings;
pub mod machine_asks;
pub mod machine_replacement;
pub mod machine_snapshots;
pub mod machine_speeds;
pub mod meta;
#[cfg(test)]
mod metadata_history_tests;
pub mod metrics;
pub mod pins;
pub mod placement_deferrals;
pub mod provider_usage;
pub mod rates;
pub mod records;
pub mod rejected;
pub mod releases;
pub mod renumber;
pub mod results;
pub mod retirements;
mod routing_migrations;
pub mod rows;
pub mod schedules;
pub mod session_titles;
pub mod shared_reads;
pub mod shed;
pub mod slices;
pub mod slow_landings;
pub mod staging_comparisons;
pub mod startups;
pub mod ticket_operations;
pub mod ticket_spend;
pub mod tickets;
mod tip_candidate;
pub mod tip_coverage;
pub mod tip_misses;
pub mod tip_rounds;
pub mod tip_streaks;
pub mod tips;
pub mod tokens;
pub mod train;
pub mod transcripts;
pub mod verdict_ages;
pub mod verdicts;
pub mod write_queue;

use crate::migrate::Migration;

/// Append migrations in order. Mark non-additive steps with `-- breaking:` (see `migrate`).
pub const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        sql: include_str!("schema.sql"),
        code: None,
    },
    Migration {
        version: 2,
        sql: include_str!("schema_metrics.sql"),
        code: None,
    },
    Migration {
        version: 3,
        sql: include_str!("feed.sql"),
        code: None,
    },
    Migration {
        version: 4,
        sql: include_str!("workers_command.sql"),
        code: None,
    },
    Migration {
        version: 5,
        sql: include_str!("dispatch_rules.sql"),
        code: None,
    },
    Migration {
        version: 6,
        sql: include_str!("flaky_details.sql"),
        code: None,
    },
    Migration {
        version: 7,
        sql: include_str!("rejected_commands.sql"),
        code: None,
    },
    Migration {
        version: 8,
        sql: include_str!("check_state_changes.sql"),
        code: None,
    },
    Migration {
        version: 9,
        sql: include_str!("listings.sql"),
        code: None,
    },
    Migration {
        version: 10,
        sql: include_str!("tip_rounds.sql"),
        code: None,
    },
    Migration {
        version: 11,
        sql: include_str!("two_budgets.sql"),
        code: None,
    },
    Migration {
        version: 12,
        sql: include_str!("capital_ids.sql"),
        code: Some(capital_ids::rewrite_text),
    },
    Migration {
        version: 13,
        sql: include_str!("session_titles.sql"),
        code: None,
    },
    Migration {
        version: 14,
        sql: include_str!("owners.sql"),
        code: Some(routing_migrations::retire_labels),
    },
    Migration {
        version: 15,
        sql: include_str!("ticket_spend.sql"),
        code: None,
    },
    Migration {
        version: 16,
        sql: include_str!("schedules.sql"),
        code: None,
    },
    Migration {
        version: 17,
        sql: include_str!("tip_misses.sql"),
        code: None,
    },
    Migration {
        version: 18,
        sql: include_str!("listing_alone.sql"),
        code: None,
    },
    Migration {
        version: 19,
        sql: include_str!("hierarchical_ids.sql"),
        code: Some(renumber::renumber_all),
    },
    Migration {
        version: 20,
        sql: include_str!("workers_state_since.sql"),
        code: None,
    },
    Migration {
        version: 21,
        sql: include_str!("verdicts.sql"),
        code: None,
    },
    Migration {
        version: 22,
        sql: include_str!("metrics_kinds.sql"),
        code: Some(metrics::prune_and_fill_kinds),
    },
    Migration {
        version: 23,
        sql: include_str!("metrics_indexes.sql"),
        code: None,
    },
    Migration {
        version: 24,
        sql: include_str!("ticket_releases.sql"),
        code: None,
    },
    Migration {
        version: 25,
        sql: include_str!("transcripts.sql"),
        code: None,
    },
    Migration {
        version: 26,
        sql: include_str!("transcript_calls.sql"),
        code: None,
    },
    Migration {
        version: 27,
        sql: include_str!("attachments.sql"),
        code: None,
    },
    Migration {
        version: 28,
        sql: include_str!("transcripts_by_ticket.sql"),
        code: None,
    },
    Migration {
        version: 29,
        sql: include_str!("transcript_sessions.sql"),
        code: None,
    },
    Migration {
        version: 30,
        sql: include_str!("machine_cli_apps.sql"),
        code: None,
    },
    Migration {
        version: 31,
        sql: include_str!("reservation_landings.sql"),
        code: None,
    },
    Migration {
        version: 32,
        sql: include_str!("fleet_settings.sql"),
        code: None,
    },
    Migration {
        version: 33,
        sql: include_str!("machine_asks.sql"),
        code: None,
    },
    Migration {
        version: 34,
        sql: "",
        code: Some(routing_migrations::owners_to_pins),
    },
    Migration {
        version: 35,
        sql: include_str!("reservation_providers.sql"),
        code: None,
    },
    Migration {
        version: 36,
        sql: include_str!("regression_verification.sql"),
        code: None,
    },
    Migration {
        version: 37,
        sql: include_str!("fix_outcomes.sql"),
        code: None,
    },
    Migration {
        version: 38,
        sql: include_str!("tip_failure.sql"),
        code: None,
    },
    Migration {
        version: 39,
        sql: include_str!("reservation_master_blocker.sql"),
        code: None,
    },
    Migration {
        version: 40,
        sql: include_str!("invalid_checks.sql"),
        code: None,
    },
    Migration {
        version: 41,
        sql: include_str!("machine_snapshots.sql"),
        code: None,
    },
    Migration {
        version: 42,
        sql: include_str!("work_estimates.sql"),
        code: None,
    },
    Migration {
        version: 43,
        sql: "ALTER TABLE machine_snapshots ADD COLUMN capacity TEXT;",
        code: None,
    },
    Migration {
        version: 44,
        sql: "ALTER TABLE machine_asks ADD COLUMN no_ticket_reason TEXT;",
        code: None,
    },
    Migration {
        version: 45,
        sql: include_str!("tree_volumes.sql"),
        code: None,
    },
    Migration {
        version: 46,
        sql: "ALTER TABLE tickets ADD COLUMN allocation INTEGER;",
        code: Some(tickets::backfill_allocation),
    },
    Migration {
        version: 47,
        sql: "",
        code: Some(fleet_settings::migrate_disk_cap),
    },
    Migration {
        version: 48,
        sql: "ALTER TABLE machine_snapshots ADD COLUMN last_disk_cleanup_at TEXT;",
        code: None,
    },
    Migration {
        version: 49,
        sql: "ALTER TABLE machine_snapshots ADD COLUMN active_memory_pressure INTEGER;",
        code: None,
    },
    Migration {
        version: 50,
        sql: "ALTER TABLE machine_snapshots ADD COLUMN fseventsd_rss_mib INTEGER;",
        code: None,
    },
    Migration {
        version: 51,
        sql: "",
        code: Some(routing_migrations::backfill_os_requirements),
    },
    Migration {
        version: 52,
        sql: "ALTER TABLE tips ADD COLUMN observed_failures TEXT;",
        code: None,
    },
    Migration {
        version: 53,
        sql: "ALTER TABLE regressions ADD COLUMN landing_attribution TEXT;",
        code: None,
    },
    Migration {
        version: 54,
        sql: include_str!("metrics_ingest.sql"),
        code: Some(metrics::number_existing_rows),
    },
    Migration {
        version: 55,
        sql: include_str!("external_edges.sql"),
        code: None,
    },
    Migration {
        version: 56,
        sql: "",
        code: Some(routing_migrations::soften_regression_pins),
    },
    Migration {
        version: 57,
        sql: include_str!("action_runs.sql"),
        code: None,
    },
    Migration {
        version: 58,
        sql: include_str!("workers_last_running.sql"),
        code: None,
    },
    Migration {
        version: 59,
        sql: include_str!("landing_recoveries.sql"),
        code: None,
    },
    Migration {
        version: 60,
        sql: include_str!("tip_round_sleep.sql"),
        code: None,
    },
    Migration {
        version: 61,
        sql: include_str!("check_retirements.sql"),
        code: None,
    },
    Migration {
        version: 62,
        sql: include_str!("landing_freeze_retries.sql"),
        code: None,
    },
    Migration {
        version: 63,
        sql: include_str!("cloud_tokens.sql"),
        code: Some(cloud_tokens::create_revoke_trigger),
    },
    Migration {
        version: 64,
        sql: include_str!("cloud_token_limits.sql"),
        code: Some(cloud_tokens::replace_revoke_trigger),
    },
    Migration {
        version: 65,
        sql: include_str!("cloud_manual_launches.sql"),
        code: None,
    },
    Migration {
        version: 66,
        sql: include_str!("listing_texts.sql"),
        code: None,
    },
    Migration {
        version: 67,
        sql: include_str!("ticket_signatures.sql"),
        code: None,
    },
    Migration {
        version: 68,
        sql: include_str!("machine_replacements.sql"),
        code: Some(machine_replacement::backfill),
    },
    Migration {
        version: 69,
        sql: include_str!("history_actors.sql"),
        code: None,
    },
    Migration {
        version: 70,
        sql: include_str!("candidates.sql"),
        code: None,
    },
    Migration {
        version: 71,
        sql: include_str!("flaky_unfiled.sql"),
        code: None,
    },
    Migration {
        version: 72,
        sql: include_str!("landing_freeze_retries_keys.sql"),
        code: None,
    },
    Migration {
        version: 73,
        sql: include_str!("fix_outcome_harness.sql"),
        code: None,
    },
    Migration {
        version: 74,
        sql: include_str!("flaky_interrupted.sql"),
        code: None,
    },
    Migration {
        version: 75,
        sql: include_str!("action_runs_reported.sql"),
        code: None,
    },
    Migration {
        version: 76,
        sql: "ALTER TABLE records ADD COLUMN bytes_freed INTEGER;",
        code: None,
    },
    Migration {
        version: 77,
        sql: "ALTER TABLE reservations ADD COLUMN waited_for_cap INTEGER NOT NULL DEFAULT 0;",
        code: None,
    },
    Migration {
        version: 78,
        sql: include_str!("cloud_token_progress.sql"),
        code: None,
    },
    Migration {
        version: 79,
        sql: "ALTER TABLE records ADD COLUMN disk TEXT;",
        code: None,
    },
    Migration {
        version: 80,
        sql: "ALTER TABLE tip_rounds ADD COLUMN decisions TEXT;",
        code: None,
    },
    Migration {
        version: 81,
        sql: include_str!("frozen_stats.sql"),
        code: None,
    },
    Migration {
        version: 82,
        sql: include_str!("emergency_history.sql"),
        code: None,
    },
    Migration {
        version: 83,
        sql: include_str!("check_run_days.sql"),
        code: None,
    },
    Migration {
        version: 84,
        sql: include_str!("tip_round_spans.sql"),
        code: None,
    },
    Migration {
        version: 85,
        // Null for units recorded before the wrapper looked for another hash of the crate.
        sql: "ALTER TABLE compile_units ADD COLUMN hash_changed INTEGER;",
        code: None,
    },
    Migration {
        version: 86,
        sql: "",
        code: Some(renumber::follow_aliases),
    },
    Migration {
        version: 87,
        sql: "ALTER TABLE machine_snapshots ADD COLUMN state_free_bytes INTEGER;",
        code: None,
    },
    Migration {
        version: 88,
        sql: include_str!("instrumentation.sql"),
        code: Some(fix_outcomes::allow_gate),
    },
    Migration {
        version: 89,
        sql: include_str!("candidate_receipts.sql"),
        code: Some(candidate_round::backfill),
    },
    Migration {
        version: 90,
        sql: include_str!("promoted_commits.sql"),
        code: None,
    },
    Migration {
        version: 91,
        sql: include_str!("incidents.sql"),
        code: None,
    },
    Migration {
        version: 92,
        sql: include_str!("cloud_executable.sql"),
        code: None,
    },
    Migration {
        version: 93,
        sql: include_str!("gate_fix_outcomes.sql"),
        code: Some(fix_outcomes::separate_gate),
    },
    Migration {
        version: 94,
        sql: include_str!("ticket_operations.sql"),
        code: None,
    },
    Migration {
        version: 95,
        sql: "ALTER TABLE candidate_receipts ADD COLUMN displaced_catches TEXT;",
        code: None,
    },
    Migration {
        version: 96,
        sql: include_str!("native_coverage.sql"),
        code: None,
    },
    Migration {
        version: 97,
        sql: include_str!("audits.sql"),
        code: None,
    },
    Migration {
        version: 98,
        sql: include_str!("platform_waivers.sql"),
        code: None,
    },
    Migration {
        version: 99,
        sql: include_str!("nightly_rotation.sql"),
        code: None,
    },
    Migration {
        version: 100,
        sql: include_str!("weekly.sql"),
        code: Some(retirements::backfill_names),
    },
    Migration {
        version: 101,
        sql: include_str!("container_failures.sql"),
        code: None,
    },
    Migration {
        version: 102,
        sql: include_str!("slices.sql"),
        code: None,
    },
    Migration {
        version: 103,
        sql: "ALTER TABLE audit_runs ADD COLUMN stopped INTEGER NOT NULL DEFAULT 0;",
        code: None,
    },
    Migration {
        version: 104,
        sql: include_str!("repair_evidence.sql"),
        code: None,
    },
    Migration {
        version: 105,
        // The last lines of a stored failure's output, readable from any machine.
        sql: "ALTER TABLE results ADD COLUMN output_tail TEXT;",
        code: None,
    },
    Migration {
        version: 106,
        // The build-ticket limit a machine had when a ticket was handed to it, which shedding
        // counts from after the limit falls for a tip round.
        sql: "ALTER TABLE handoffs ADD COLUMN build_limit INTEGER;",
        code: None,
    },
    Migration {
        version: 107,
        sql: include_str!("train.sql"),
        code: None,
    },
    Migration {
        version: 108,
        sql: include_str!("train_repairs.sql"),
        code: None,
    },
    Migration {
        version: 109,
        // Only a landing under the deferred repair can nominate a replacement.
        sql: "ALTER TABLE train_dispositions ADD COLUMN replacement TEXT;",
        code: None,
    },
    Migration {
        version: 110,
        sql: "ALTER TABLE candidate_receipts ADD COLUMN train_pending INTEGER;
              CREATE INDEX candidate_train_pending ON candidate_receipts(train_pending)
                  WHERE train_pending > 0;",
        code: None,
    },
    Migration {
        version: 111,
        sql: "ALTER TABLE machines ADD COLUMN train_version INTEGER;",
        code: None,
    },
    Migration {
        version: 112,
        sql: include_str!("train_rounds.sql"),
        code: None,
    },
    Migration {
        version: 113,
        sql: include_str!("train_remedies.sql"),
        code: None,
    },
    Migration {
        version: 114,
        sql: include_str!("train_timeline.sql"),
        code: Some(train::timeline::backfill),
    },
    Migration {
        version: 115,
        sql: include_str!("train_switch_offs.sql"),
        code: None,
    },
    Migration {
        version: 116,
        sql: include_str!("train_deferred.sql"),
        code: None,
    },
    Migration {
        version: 117,
        sql: include_str!("train_portable.sql"),
        code: None,
    },
    Migration {
        version: 118,
        sql: "ALTER TABLE records ADD COLUMN base_sha TEXT;",
        code: None,
    },
    Migration {
        version: 119,
        sql: include_str!("train_evidence_parts.sql"),
        code: None,
    },
    Migration {
        version: 120,
        sql: include_str!("train_partial.sql"),
        code: None,
    },
    Migration {
        version: 121,
        sql: include_str!("flaky_ticket.sql"),
        code: None,
    },
    Migration {
        version: 122,
        sql: include_str!("train_generations.sql"),
        code: None,
    },
    Migration {
        version: 123,
        sql: include_str!("dropped_finds.sql"),
        code: None,
    },
    Migration {
        version: 124,
        sql: "-- Copies the incidents' broken-build fields to their new names (see `build_names`).",
        code: Some(build_names::rename),
    },
    Migration {
        version: 125,
        // Both dashboard forecasts and file resolution used to read every ticket body.
        sql: "CREATE INDEX tickets_estimated ON tickets(estimate_minutes, type)
              WHERE estimate_minutes IS NOT NULL AND type NOT IN ('epic', 'milestone', 'meta');
              CREATE INDEX tickets_landed ON tickets(landed) WHERE landed IS NOT NULL;",
        code: None,
    },
    Migration {
        version: 126,
        sql: "ALTER TABLE machine_snapshots ADD COLUMN urgent_wait TEXT;",
        code: None,
    },
    Migration {
        version: 127,
        sql: include_str!("lease_holds.sql"),
        code: None,
    },
    Migration {
        version: 128,
        sql: include_str!("staging_comparisons.sql"),
        code: None,
    },
    Migration {
        version: 129,
        sql: "ALTER TABLE tip_rounds ADD COLUMN tree_wait_s REAL;",
        code: None,
    },
    Migration {
        version: 130,
        sql: "ALTER TABLE records ADD COLUMN waiting_for TEXT;",
        code: None,
    },
    Migration {
        version: 131,
        sql: include_str!("hub_reads.sql"),
        code: Some(shared_reads::create_triggers),
    },
    Migration {
        version: 132,
        sql: include_str!("train_refused_repairs.sql"),
        code: None,
    },
    Migration {
        version: 133,
        sql: include_str!("staging_refusals.sql"),
        code: None,
    },
    Migration {
        version: 134,
        sql: include_str!("landing_protection.sql"),
        code: Some(landing_protection::create_trigger),
    },
    Migration {
        version: 135,
        // A cloud session's ID does not name the account that ran it.
        sql: "ALTER TABLE transcript_sessions ADD COLUMN provider TEXT;",
        code: None,
    },
    Migration {
        version: 136,
        // How long the ticket's landings that ended were protected (see `landing_protection`).
        sql: "ALTER TABLE landing_conflicts ADD COLUMN protected_s REAL NOT NULL DEFAULT 0;",
        code: None,
    },
    Migration {
        version: 137,
        // The slow-landings upkeep step reads only tickets landed in the last 26 hours.
        sql: "CREATE INDEX tickets_landed_at ON tickets(landed_at) WHERE landed_at IS NOT NULL;",
        code: None,
    },
    Migration {
        version: 138,
        sql: crate::listing_frames::SCHEMA,
        code: None,
    },
    Migration {
        version: 139,
        sql: "ALTER TABLE machines ADD COLUMN toolchains TEXT;",
        code: None,
    },
    Migration {
        version: 140,
        sql: include_str!("train_join_steps.sql"),
        code: None,
    },
    Migration {
        version: 141,
        // When the session of a cloud work token landed its ticket (`cloud_tokens::note_landing`).
        sql: "ALTER TABLE cloud_tokens ADD COLUMN landed_at TEXT;",
        code: None,
    },
    Migration {
        version: 142,
        // The landings that ended without landing. A few hundred of a day's 200,000 records are
        // theirs, so the ledger finds them through an index of their own.
        sql: "ALTER TABLE records ADD COLUMN refusal TEXT;
              CREATE INDEX records_land_refusals ON records(at) WHERE verb = 'land-refusal';",
        code: None,
    },
];

mod opening;
pub use opening::{JOURNAL_SIZE_LIMIT, open, open_in_memory, open_read_only};

#[cfg(test)]
#[path = "schema_tests.rs"]
mod tests;
