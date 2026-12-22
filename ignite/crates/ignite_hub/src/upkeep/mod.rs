//! Hub upkeep: what the hub does by itself, on one thread, with time from the `Clock` trait.
//!
//! Each pass of [`Upkeep::pass`]:
//!
//! - records the version the daemon on the hub's machine asked the hub to report, for a release
//!   that changes none of the hub's code ([`adopt_version`]);
//! - expires reservations, restores [`machine_states`] and releases claims on [`offline`] hosts;
//! - confirms repairs after ticket closure and a fresh pass ([`regressions`]);
//! - files remedies for test-only regression fixes and flakes, and switches off ordinary
//!   checks that fail for those reasons ([`invalid_checks`], [`flaky`]);
//! - files a P1 ticket for an epic in which nothing can start ([`stuck`]);
//! - gives back a claim whose session stopped, went idle or has been inactive for six hours,
//!   by asking its daemon to stop the session or, failing that, releasing it at the hub
//!   ([`stuck::release_held`]);
//! - files a P0 ticket for a person when a machine that is not off stops reporting for half
//!   an hour ([`silent`]);
//! - files justiciar tickets for sustained machine resource stalls ([`resource_stalls`]);
//! - freezes landings across the fleet when `master` falls six hours behind, files a
//!   postmortem ticket for the stall, and ends the freeze once `master` catches up
//!   ([`freeze`]);
//! - moves the holds that `ignite release --hold-until freeze` put on tickets along with the
//!   emergency in force, and ends them once no emergency refuses the ticket's landing
//!   ([`freeze_holds`]);
//! - files one ticket for each kind of automatic ticket that workers closed three times in a
//!   row with no result, and holds back new tickets of that kind ([`filing_loops`]);
//! - files the copy of each meta-ticket whose schedule says one is due ([`schedules`]);
//! - requests a run of each dashboard action whose schedule says one is due, and files a ticket
//!   for each scheduled run that failed ([`action_schedule`]);
//! - opens the tickets the hub filed pending once their automated source has a positive
//!   allocation, its own or the General pool's ([`source_release`]);
//! - closes tickets whose fault has stayed clear for an hour, unless a person touched them or
//!   a worker holds them, and settles regressions as soon as verification confirms the fix
//!   ([`clearing`]);
//! - deletes efficiency rows older than any reader needs, a few small batches at a time
//!   (`ignite_store::hub::metrics::delete_expired`);
//! - deletes transcript digest lines a week after they arrived
//!   (`ignite_store::hub::transcripts::delete_expired`);
//! - corrects duplicated batch prices, prunes expired results, aggregates, repair evidence
//!   (`ignite_store::hub::replay_evidence::prune`), the evidence of old trains
//!   (`ignite_store::hub::train::retention::prune`) and cloud reservations, and returns free
//!   database pages to the filesystem;
//! - once an hour, removes the attachment files of tickets closed long ago or beyond the
//!   budget, and files a ticket when open tickets alone fill it ([`attachments`]);
//! - keeps the newest build artifacts of each kind within their budget, and deletes uploads
//!   abandoned an hour ago (`crate::artifacts::ArtifactFiles::tidy`);
//! - once an hour, measures each machine's speed from the last week's check records, which
//!   dispatch uses to send work that holds `master` back to the fastest machine
//!   (`ignite_store::hub::machine_speeds`);
//! - once an hour, measures each family's start-up, which requests read instead of measuring
//!   it themselves (`ignite_store::hub::startups`);
//! - once an hour, measures each family's oldest `master` verdict, which the train report shows
//!   (`ignite_store::hub::verdict_ages`);
//! - takes an hourly snapshot of the database without its caches and measurements, and a daily
//!   export ([`backup`]). When the volume has too little space for the snapshot, it frees what
//!   it can and records the shortfall for `ignite doctor` ([`reclaim`]).
//!
//! The routes call the rest as reports arrive: a landing a tip round reverted ([`reverted::file`]),
//! a regression ([`regressions::file`], which
//! records why tip verification missed a check a landing found failing, in [`missed`]), a check
//! still incomplete after its attempts ([`stuck::incomplete`]), a cache audit that disagreed
//! ([`stuck::audit`]), an exploration find ([`explore::find`]) and a pass that replaced another
//! machine's failure ([`machines::disagreement`]), and a heartbeat from a machine whose claims
//! were released for silence ([`returning::reconcile`]). The dashboard asks [`machines::unassignable`]
//! for tickets that no machine can take.
//!
//! Automatic tickets match earlier faults by signature ([`signature`], [`filing`]).
//! Exploration findings also share a limited set of tickets waiting for approval.

pub mod action_schedule;
pub mod adopt_version;
pub mod attachments;
pub mod backup;
pub mod clearing;
mod clearing_kinds;
pub(crate) mod culprit_affinity;
pub mod explore;
pub mod filing;
pub mod filing_limit;
pub mod filing_loops;
mod flaky;
pub mod freeze;
pub mod freeze_holds;
pub(crate) mod incidents;
mod invalid_checks;
pub mod justiciar;
pub mod last_holder;
pub mod machine_states;
pub mod machines;
mod master_lag;
pub mod missed;
pub mod offline;
mod open_holds;
pub(crate) mod orphaned_off;
mod platform_wait;
mod regression_stalls;
mod train_finished;
mod train_repairs;
mod train_stalls;
mod train_unattributed;
pub(crate) mod triage;
#[cfg(test)]
pub(crate) use regression_stalls::INACTIVE_SECONDS as REGRESSION_INACTIVE_SECONDS;
mod native_rescue;
pub mod reclaim;
pub mod regressions;
pub mod release_lag;
mod resource_stalls;
pub mod returning;
pub mod reverted;
pub mod schedules;
pub mod signature;
pub mod silent;
mod snapshot_copy;
pub mod source_release;
pub mod stuck;
mod tip_round_ends;
mod unproven_holds;
mod verdict_bound;
pub mod verifications;

#[cfg(test)]
mod action_schedule_tests;
#[cfg(test)]
mod adopt_version_tests;
#[cfg(test)]
mod attachments_tests;
#[cfg(test)]
mod clearing_tests;
#[cfg(test)]
mod flaky_ticket_tests;
#[cfg(test)]
mod freeze_tests;
#[cfg(test)]
mod guard_tests;
#[cfg(test)]
mod justiciar_recovery_tests;
#[cfg(test)]
mod justiciar_tests;
#[cfg(test)]
mod master_lag_tests;
#[cfg(test)]
mod missed_tests;
#[cfg(test)]
mod open_holds_tests;
#[cfg(test)]
mod platform_wait_tests;
#[cfg(test)]
mod regression_stalls_location_tests;
#[cfg(test)]
mod regression_stalls_off_tests;
#[cfg(test)]
mod regression_stalls_replay;
#[cfg(test)]
mod remedy_marks_tests;
#[cfg(test)]
mod resource_stalls_tests;
#[cfg(test)]
mod reverted_tests;
#[cfg(test)]
mod schedules_tests;
#[cfg(test)]
mod source_release_tests;
#[cfg(test)]
mod staging_landings_tests;
#[cfg(test)]
mod stuck_held_tests;
#[cfg(test)]
mod stuck_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod unproven_holds_tests;

use crate::routes::dispatch::adaptive;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rusqlite::Connection;

use ignite_core::actions::Actions;
use ignite_core::config::Rules;
use ignite_core::time::Timestamp;
use ignite_core::traits::Clock;
use ignite_os::system::{DiskSpace, disk_space};
use ignite_store::hub::fleet;
use ignite_store::{Result, StoreError};

/// How often the hub takes a snapshot of its database.
pub const BACKUP_SECONDS: f64 = 3_600.0;

/// How long the thread waits between passes.
pub const PASS_SECONDS: u64 = 60;

/// A step that takes this long is named on standard error. Writers wait at most 20 s for the
/// write lock (`ignite_store::hub::write_queue::WAIT`), so a step this slow that writes can
/// make them fail.
const SLOW_STEP: Duration = Duration::from_secs(2);

/// What one pass did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UpkeepReport {
    pub lapsed_reservations: u32,
    /// Tickets whose claim the hub released: their machine went offline, no Ignite session or
    /// machine held them, or their session stopped or went idle and its daemon did not release
    /// them when asked.
    pub released_claims: Vec<String>,
    /// Lapsed claims closed as landed after their commits were found on `staging`.
    pub landed_claims: Vec<String>,
    /// Tickets created or commented on.
    pub tickets_filed: Vec<String>,
    pub regressions_fixed: Vec<String>,
    /// Tickets closed because the fault they report cleared ([`clearing`]) or `staging` moved
    /// past the commit they asked to verify ([`verifications`]).
    pub tickets_closed: Vec<String>,
    pub checks_switched_off: Vec<String>,
    /// Checks restored after they were switched off by imported flake verdicts.
    pub checks_restored: Vec<String>,
    /// Efficiency rows deleted for being older than any reader needs.
    pub metrics_deleted: usize,
    /// `Some(true)` when this pass froze landings because `master` fell far behind, and
    /// `Some(false)` when it ended the freeze because `master` caught up ([`freeze`]).
    pub landings_frozen: Option<bool>,
    /// Tickets whose attachment files were removed.
    pub attachments_removed: Vec<String>,
    /// Build artifacts and abandoned uploads deleted ([`crate::artifacts::ArtifactFiles::tidy`]).
    pub artifacts_deleted: Vec<String>,
    /// Runs of scheduled dashboard actions requested ([`action_schedule`]).
    pub actions_requested: Vec<i64>,
    /// The version the hub took on from [`adopt_version::FILE`] on this pass.
    pub adopted_version: Option<String>,
    pub snapshot: Option<PathBuf>,
    pub export: Option<PathBuf>,
    /// What this pass freed because the volume was too full for a snapshot ([`reclaim`]).
    pub reclaimed: Option<reclaim::Reclaimed>,
}

/// The upkeep thread's state between passes.
#[derive(Debug)]
pub struct Upkeep {
    /// Where snapshots and exports go; `None` takes none.
    backups: Option<PathBuf>,
    rules: Rules,
    master: Option<String>,
    last_snapshot: Option<Timestamp>,
    last_export_day: Option<String>,
    /// The attachment files to keep within their budget; `None` tidies none.
    attachments: Option<crate::attachments::AttachmentFiles>,
    last_tidy: Option<Timestamp>,
    /// The build artifacts to keep to the newest of each kind; `None` tidies none.
    artifacts: Option<crate::artifacts::ArtifactFiles>,
    /// The dashboard actions, whose scheduled runs upkeep requests.
    actions: Actions,
    /// The hub's local time minus UTC now, in minutes, against which an action's `at` is read.
    local_offset: fn() -> i32,
    /// The hub's directory, where [`adopt_version::FILE`] is read; `None` reads none.
    hub_dir: Option<PathBuf>,
    /// The repository checked for landed commits before releasing a lapsed claim.
    staging: Option<crate::staging_landings::StagingRepo>,
}

impl Upkeep {
    /// Upkeep that writes backups into `backups`, continuing from the newest ones there.
    pub fn new(backups: Option<PathBuf>) -> Result<Self> {
        let (last_snapshot, last_export_day) = match &backups {
            Some(dir) => (
                backup::snapshots(dir)?.first().map(|(at, _)| *at),
                backup::last_export_day(dir),
            ),
            None => (None, None),
        };
        Ok(Upkeep {
            backups,
            rules: Rules::default(),
            master: None,
            last_snapshot,
            last_export_day,
            attachments: None,
            last_tidy: None,
            artifacts: None,
            actions: Actions::default(),
            local_offset: ignite_os::system::local_offset_minutes,
            hub_dir: None,
            staging: None,
        })
    }

    /// Uses the repository's protected check list for automatic switching.
    #[must_use]
    pub fn with_rules(mut self, rules: Rules) -> Self {
        self.rules = rules;
        self
    }

    /// The same upkeep, also requesting the scheduled runs of `actions`.
    #[must_use]
    pub fn with_actions(mut self, actions: Actions) -> Self {
        self.actions = actions;
        self
    }

    /// The same upkeep, reading the hub's local time offset from `offset` instead of the
    /// operating system, for tests.
    #[must_use]
    pub fn with_local_offset(mut self, offset: fn() -> i32) -> Self {
        self.local_offset = offset;
        self
    }

    /// The same upkeep, also taking on the version in `dir`'s [`adopt_version::FILE`] on every
    /// pass.
    #[must_use]
    pub fn with_hub_dir(mut self, dir: PathBuf) -> Self {
        self.hub_dir = Some(dir);
        self
    }

    /// The same upkeep, also keeping `files` within their budget once an hour.
    #[must_use]
    pub fn with_attachments(mut self, files: crate::attachments::AttachmentFiles) -> Self {
        self.attachments = Some(files);
        self
    }

    /// The same upkeep, also tidying the build artifacts `files` on every pass.
    #[must_use]
    pub fn with_artifacts(mut self, files: crate::artifacts::ArtifactFiles) -> Self {
        self.artifacts = Some(files);
        self
    }

    /// The same upkeep, also checking `staging` for already-landed commits before releasing
    /// lapsed claims.
    #[must_use]
    pub fn with_staging(mut self, staging: crate::staging_landings::StagingRepo) -> Self {
        self.staging = Some(staging);
        self
    }

    /// One pass. A step that fails does not stop the steps after it; the first error is
    /// returned after all have run.
    pub fn pass(&mut self, conn: &mut Connection, now: Timestamp) -> Result<UpkeepReport> {
        self.pass_with_backup_space(conn, || now, &disk_space)
    }

    /// Files the meta-ticket copies and requests the dashboard action runs that their schedules
    /// say are due, and files the failures of scheduled runs.
    fn file_scheduled(
        &self,
        conn: &mut Connection,
        now: Timestamp,
        steps: &mut Steps,
        report: &mut UpkeepReport,
    ) {
        steps.keep(
            "explore::schedule",
            explore::schedule(conn, now, (self.local_offset)())
                .map(|jobs| report.tickets_filed.extend(jobs)),
        );
        steps.keep(
            "explore::shortfalls",
            explore::shortfalls(conn, now).map(|filed| report.tickets_filed.extend(filed)),
        );
        steps.keep(
            "schedules::file_due",
            schedules::file_due(conn, now).map(|copies| report.tickets_filed.extend(copies)),
        );
        if self
            .actions
            .run
            .iter()
            .any(|a| a.every_minutes.is_some() || a.at.is_some())
        {
            steps.keep(
                "action_schedule::request_due",
                action_schedule::request_due(conn, &self.actions, now, (self.local_offset)())
                    .map(|runs| report.actions_requested = runs),
            );
        }
        // Always, so that a run of an action whose schedule was removed is still reported.
        steps.keep(
            "action_schedule::report_failures",
            action_schedule::report_failures(conn, &self.actions, now)
                .map(|filed| note(report, filed)),
        );
    }

    fn pass_with_backup_space(
        &mut self,
        conn: &mut Connection,
        read_clock: impl Fn() -> Timestamp,
        measure: &impl Fn(&Path) -> std::io::Result<DiskSpace>,
    ) -> Result<UpkeepReport> {
        let now = read_clock();
        let mut report = UpkeepReport::default();
        let mut steps = Steps::new();
        // First, so that daemons follow a new release as soon as the pass starts.
        if let Some(dir) = &self.hub_dir {
            steps.keep(
                "adopt_version::adopt",
                adopt_version::adopt(conn, dir).map(|adopted| report.adopted_version = adopted),
            );
        }
        let mut staging = self
            .staging
            .as_ref()
            .map(crate::staging_landings::StagingCheck::new);
        lapse_and_release(conn, now, staging.as_mut(), &mut steps, &mut report);
        self.check_remedies(conn, now, &mut steps, &mut report);
        steps.keep(
            "silent::machines_silent",
            silent::machines_silent(conn, now).map(|filed| note(&mut report, filed)),
        );
        steps.keep(
            "stuck::stuck_epics",
            stuck::stuck_epics(conn, now).map(|filed| note(&mut report, filed)),
        );
        steps.keep(
            "stuck::release_held",
            stuck::release_held_checking(conn, now, staging.as_mut(), &mut report.landed_claims)
                .map(|released| {
                    report.released_claims.extend(released);
                }),
        );
        freeze_and_holds(conn, &self.rules, now, &mut steps, &mut report);
        self.recover_failed_tips(conn, now, &mut steps, &mut report);
        steps.keep(
            "resource_stalls::file",
            resource_stalls::file(conn, now).map(|filed| note(&mut report, filed)),
        );
        // Earlier upkeep can outlast the pickup window for a run dated at the pass start.
        self.file_scheduled(conn, read_clock(), &mut steps, &mut report);
        if let Some(files) = self.attachments.clone()
            && self
                .last_tidy
                .is_none_or(|last| now.seconds_since(last) >= attachments::TIDY_SECONDS)
        {
            self.last_tidy = Some(now);
            steps.keep(
                "attachments::tidy",
                attachments::tidy(conn, &files, now).map(|tidied| {
                    report.attachments_removed = tidied.removed;
                    note(&mut report, tidied.filed.into_iter().collect());
                }),
            );
        }
        // Listing one directory of a few files is cheap enough for every pass.
        if let Some(files) = &self.artifacts {
            match files.tidy(now) {
                Ok(deleted) => report.artifacts_deleted = deleted,
                Err(error) => steps.keep(
                    "artifacts::tidy",
                    Err(StoreError::Invalid(format!(
                        "tidying the build artifacts: {error}"
                    ))),
                ),
            }
            files.mirror_pending();
        }
        steps.keep(
            "filing_loops::file",
            filing_loops::file(conn, now).map(|filed| note(&mut report, filed)),
        );
        // After every step that files, so that it counts the tickets filed on this pass.
        steps.keep(
            "filing_limit::file",
            filing_limit::file(conn, now).map(|filed| note(&mut report, filed)),
        );
        // After every step that files, so a ticket filed on this pass opens on the same pass.
        steps.keep(
            "source_release::release",
            source_release::release(conn, now).map(|_| ()),
        );
        steps.keep(
            "open_holds::drop_assignees",
            open_holds::drop_assignees(conn, now).map(|_| ()),
        );
        // After every step that files, so a fault seen again on this pass keeps its ticket open.
        steps.keep(
            "clearing::close_cleared",
            clearing::close_cleared(conn, now).map(|closed| report.tickets_closed.extend(closed)),
        );
        steps.keep(
            "checks::repair_batch_costs",
            ignite_store::hub::checks::repair_batch_costs(conn),
        );
        steps.keep("dispatch::drain", adaptive::refresh(conn, now));
        delete_expired(conn, now, &mut steps, &mut report);
        self.backups(conn, now, &mut steps, &mut report, measure);
        steps.finish()?;
        Ok(report)
    }

    /// File missing regressions before checking which failures still need an incident.
    fn recover_failed_tips(
        &self,
        conn: &mut Connection,
        now: Timestamp,
        steps: &mut Steps,
        report: &mut UpkeepReport,
    ) {
        steps.keep(
            "regressions::file_latest_failed_tip",
            regressions::file_latest_failed_tip(conn, now)
                .map(|filed| report.tickets_filed.extend(filed)),
        );
        steps.keep(
            "incidents::pass",
            self.incident_pass(conn, now)
                .map(|filed| note(report, filed)),
        );
        steps.keep(
            "train_finished::file",
            train_finished::file(conn, now).map(|filed| note(report, filed.into_iter().collect())),
        );
        steps.keep(
            "justiciar::master_lag",
            master_lag_when_inactive(conn, now).map(|filed| note(report, filed)),
        );
        // After the train's own alerts, so a stall they already own is added to them.
        steps.keep(
            "train_stalls::file",
            train_stalls::file(conn, now).map(|filed| note(report, filed)),
        );
        steps.keep(
            "verdict_bound::file",
            verdict_bound::file(conn, now).map(|filed| note(report, filed)),
        );
    }

    /// The pass's steps that file remedies for invalid regressions and flakes, and switch off
    /// checks that fail for those reasons or whose holds were never proven.
    fn check_remedies(
        &self,
        conn: &mut Connection,
        now: Timestamp,
        steps: &mut Steps,
        report: &mut UpkeepReport,
    ) {
        let rules = match crate::rules::reviewed(conn, &self.rules) {
            Ok(rules) => rules,
            Err(error) => return steps.keep("review protection", Err(error)),
        };
        for result in [
            invalid_checks::review(conn, &rules, now),
            flaky::handle(conn, &rules, now),
        ] {
            steps.keep(
                "invalid_checks::regressions and flaky::handle",
                result.map(|remedy| {
                    report.checks_switched_off.extend(remedy.switched_off);
                    note(report, remedy.filed);
                }),
            );
        }
        steps.keep(
            "unproven_holds::switch_off",
            unproven_holds::switch_off(conn, &rules, now)
                .map(|off| report.checks_switched_off.extend(off)),
        );
        steps.keep(
            "unproven_holds::restore_orphaned",
            unproven_holds::restore_orphaned(conn, now)
                .map(|filed| report.tickets_filed.extend(filed)),
        );
        steps.keep(
            "orphaned_off::alert_unowned",
            orphaned_off::alert_unowned(conn, now).map(|filed| note(report, filed)),
        );
        // After every step that switches a check off, so the failed tip it held back is
        // selected again on the same pass.
        steps.keep(
            "tips::return_to_switched_off",
            ignite_store::hub::tips::return_to_switched_off(conn, now).map(|_| ()),
        );
    }

    /// The pass's backup steps: a snapshot and an export when they are due.
    fn backups(
        &mut self,
        conn: &Connection,
        now: Timestamp,
        steps: &mut Steps,
        report: &mut UpkeepReport,
        measure: &impl Fn(&Path) -> std::io::Result<DiskSpace>,
    ) {
        if let Some(dir) = self.backups.clone() {
            match backup::remove_abandoned(&dir) {
                Ok(()) => {
                    let due = self.backups_due(conn, &dir, now, report, measure);
                    self.answer_shortfall(conn, now, due.as_ref().err(), steps, report);
                    steps.keep("backup::snapshot and export", due);
                    steps.keep(
                        "backup::compress_existing",
                        backup::compress_existing(&dir, measure),
                    );
                }
                Err(error) => steps.keep("backup::remove_abandoned", Err(error)),
            }
        }
    }

    /// Reclaims space and records the shortfall when `error` is a snapshot refused for space,
    /// and removes the record once a snapshot is written.
    fn answer_shortfall(
        &self,
        conn: &Connection,
        now: Timestamp,
        error: Option<&StoreError>,
        steps: &mut Steps,
        report: &mut UpkeepReport,
    ) {
        let marker = |result: std::io::Result<()>| {
            result.map_err(|e| StoreError::Invalid(format!("the space shortfall record: {e}")))
        };
        match error {
            Some(error) if backup::is_shortfall(error) => {
                steps.keep(
                    "reclaim::reclaim",
                    reclaim::reclaim(conn, now, self.artifacts.as_ref())
                        .map(|freed| report.reclaimed = Some(freed)),
                );
                if let Some(dir) = &self.hub_dir {
                    let reason = error.to_string();
                    steps.keep("reclaim::mark", marker(reclaim::mark(dir, now, &reason)));
                }
            }
            _ if report.snapshot.is_some() => {
                if let Some(dir) = &self.hub_dir {
                    steps.keep("reclaim::clear", marker(reclaim::clear(dir)));
                }
            }
            _ => {}
        }
    }

    fn backups_due(
        &mut self,
        conn: &Connection,
        dir: &Path,
        now: Timestamp,
        report: &mut UpkeepReport,
        measure: &impl Fn(&Path) -> std::io::Result<DiskSpace>,
    ) -> Result<()> {
        if self
            .last_snapshot
            .is_none_or(|last| now.seconds_since(last) >= BACKUP_SECONDS)
        {
            report.snapshot = Some(backup::snapshot_with_space(conn, dir, now, measure)?);
            self.last_snapshot = Some(now);
        }
        if self.last_export_day.as_deref() != Some(now.day().as_str()) {
            report.export = Some(backup::export(conn, dir, now)?);
            self.last_export_day = Some(now.day());
        }
        Ok(())
    }

    /// Runs a pass every minute until the process ends. A failed pass is reported on standard
    /// error and the next one runs as usual.
    pub fn run(mut self, mut conn: Connection, clock: &dyn Clock) -> ! {
        loop {
            if let Err(error) = self.pass_with_backup_space(&mut conn, || clock.now(), &disk_space)
            {
                eprintln!("ignite hub upkeep: {error}");
            }
            std::thread::sleep(Duration::from_secs(PASS_SECONDS));
        }
    }
}

/// Freezes or lifts the landings freeze ([`freeze`]), then moves the holds of released tickets
/// along with it ([`freeze_holds`]), so a freeze lifted on this pass ends its holds too.
fn freeze_and_holds(
    conn: &mut Connection,
    rules: &Rules,
    now: Timestamp,
    steps: &mut Steps,
    report: &mut UpkeepReport,
) {
    steps.keep(
        "freeze::pass",
        freeze::pass(conn, rules, now).map(|freeze| {
            if freeze.lifted {
                report.landings_frozen = Some(false);
            } else if freeze.frozen {
                report.landings_frozen = Some(true);
            }
            note(report, freeze.filed);
        }),
    );
    steps.keep(
        "freeze_holds::sync",
        freeze_holds::sync(conn, now).map(drop),
    );
}

/// The pass's first steps: reservations and machine states that lapsed, claims released, and
/// regressions and imported flakes that recovered.
fn lapse_and_release(
    conn: &mut Connection,
    now: Timestamp,
    mut staging: Option<&mut crate::staging_landings::StagingCheck<'_>>,
    steps: &mut Steps,
    report: &mut UpkeepReport,
) {
    steps.keep(
        "fleet::lapse",
        fleet::lapse(conn, now).map(|lapsed| {
            report.lapsed_reservations = u32::try_from(lapsed.len()).unwrap_or(u32::MAX);
        }),
    );
    steps.keep(
        "machine_states::lapse",
        machine_states::lapse(conn, now).map(|_| ()),
    );
    steps.keep(
        "machine_states::drain",
        machine_states::drain(conn, now).map(|_| ()),
    );
    steps.keep(
        "placement_deferrals::prune",
        ignite_store::hub::placement_deferrals::prune(conn),
    );
    steps.keep(
        "offline::release_claims",
        offline::release_claims_checking(
            conn,
            now,
            staging.as_deref_mut(),
            &mut report.landed_claims,
        )
        .map(|released| report.released_claims = released),
    );
    if let Some(check) = staging.as_deref_mut() {
        steps.keep(
            "release_lag::file",
            release_lag::file(conn, check, now).map(|filed| note(report, filed)),
        );
    }
    steps.keep(
        "verifications::close_superseded",
        verifications::close_superseded(conn, staging, now)
            .map(|closed| report.tickets_closed.extend(closed)),
    );
    steps.keep(
        "offline::release_unheld",
        offline::release_unheld(conn, now).map(|released| {
            report.released_claims.extend(released);
        }),
    );
    steps.keep(
        "regressions::mark_fixed",
        regressions::mark_fixed(conn).map(|fixed| report.regressions_fixed = fixed),
    );
    steps.keep(
        "flaky::recover_imported",
        flaky::recover_imported(conn, now).map(|restored| report.checks_restored = restored),
    );
}

/// The pass's steps that delete rows older than any reader needs.
fn delete_expired(conn: &Connection, now: Timestamp, steps: &mut Steps, report: &mut UpkeepReport) {
    steps.keep(
        "metrics::delete_expired",
        ignite_store::hub::metrics::delete_expired(conn, now)
            .map(|deleted| report.metrics_deleted = deleted),
    );
    steps.keep(
        "machine_snapshots::delete_expired",
        ignite_store::hub::machine_snapshots::delete_expired(conn, now).map(|_| ()),
    );
    steps.keep(
        "listings::prune",
        ignite_store::hub::listings::prune(conn).map(|_| ()),
    );
    steps.keep(
        "train::retention::prune",
        ignite_store::hub::train::retention::prune(conn).map(|_| ()),
    );
    steps.keep(
        "machine_speeds::refresh",
        ignite_store::hub::machine_speeds::refresh(conn, now).map(|_| ()),
    );
    steps.keep(
        "startups::refresh",
        ignite_store::hub::startups::refresh(conn, now).map(|_| ()),
    );
    steps.keep(
        "verdict_ages::refresh",
        ignite_store::hub::verdict_ages::refresh(conn, now).map(|_| ()),
    );
    steps.keep(
        "transcripts::delete_expired",
        ignite_store::hub::transcripts::delete_expired(conn, now).map(|_| ()),
    );
    steps.keep(
        "results::prune",
        ignite_store::hub::results::prune(conn, now).map(|_| ()),
    );
    steps.keep(
        "check_run_days::prune",
        ignite_store::hub::check_run_days::prune(conn, now).map(|_| ()),
    );
    steps.keep(
        "replay_evidence::prune",
        ignite_store::hub::replay_evidence::prune(conn, now).map(|_| ()),
    );
    // After the deletions above, so the pages they freed go back to the filesystem.
    steps.keep(
        "compaction::release_free_pages",
        ignite_store::hub::compaction::release_free_pages(conn),
    );
    // After `fleet::lapse`, so a reservation that lapsed on this pass ends its tokens now.
    steps.keep(
        "cloud_tokens::revoke_unheld",
        ignite_store::hub::cloud_tokens::revoke_unheld(conn, now).map(|_| ()),
    );
    steps.keep(
        "cloud_tokens::delete_expired",
        ignite_store::hub::cloud_tokens::delete_expired(conn, now).map(|_| ()),
    );
}

/// The steps of one pass: the first error, and the steps that were slow. Each step runs while
/// its call to [`Steps::keep`] is built, so the time since the previous call is that step's. A
/// step that holds the write lock for long makes every other writer wait, so slow steps are
/// named on standard error.
struct Steps {
    last: Instant,
    slow: Vec<String>,
    first_error: Option<StoreError>,
}

impl Steps {
    fn new() -> Self {
        Steps {
            last: Instant::now(),
            slow: Vec::new(),
            first_error: None,
        }
    }

    /// Records the result of the step `step`, which just ended.
    fn keep(&mut self, step: &str, result: Result<()>) {
        let took = self.last.elapsed();
        self.last = Instant::now();
        if took >= SLOW_STEP {
            self.slow
                .push(format!("{step} {:.1} s", took.as_secs_f64()));
        }
        if let Err(error) = result
            && self.first_error.is_none()
        {
            self.first_error = Some(error);
        }
    }

    /// Names the slow steps, and returns the first error.
    fn finish(self) -> Result<()> {
        if !self.slow.is_empty() {
            eprintln!("ignite hub upkeep: slow steps: {}", self.slow.join(", "));
        }
        self.first_error.map_or(Ok(()), Err)
    }
}

/// Runs `justiciar::master_lag` only when candidate verification's incident state machine is off.
fn master_lag_when_inactive(conn: &mut Connection, now: Timestamp) -> Result<Vec<filing::Filed>> {
    if ignite_store::hub::incidents::active(conn)? {
        Ok(Vec::new())
    } else {
        justiciar::master_lag(conn, now)
    }
}

/// Records the tickets that a filing created or updated.
fn note(report: &mut UpkeepReport, filed: Vec<filing::Filed>) {
    for filed in filed {
        if filed.change != filing::Change::Unchanged {
            report.tickets_filed.push(filed.ticket);
        }
    }
}

/// Parses a time stored in the hub's database.
fn parse_time(text: &str) -> Result<Timestamp> {
    Timestamp::parse(text)
        .map_err(|error| StoreError::Invalid(format!("stored time {text:?}: {error}")))
}

mod strings;
use strings::{hex, tail};
