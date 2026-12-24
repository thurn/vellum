//! Count build tickets at handoff, before their trees have acquired build slots.
//! The hub counts its own reservations and claims in the transaction that makes a reservation.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::admission::COMPILES_FROM_CORES;
use crate::capacity::{BYTES_PER_GB, BYTES_PER_GIB};
use crate::dispatch::{JUSTICIAR, ReadyTicket, TicketKind};
use crate::ids::TicketId;
use crate::protocol::machine_state::StartBlock;
use crate::protocol::tickets::{INCIDENT_LABEL, TRAIN_REPAIR_LABEL};
use crate::shares::{URGENT_TICKET_ALLOCATION, urgent};
use crate::time::Timestamp;

/// How long commands have to wait on a busy host before ordinary handoffs stop.
pub const BACKLOG_SECONDS: u32 = 120;
/// Identifies the build limit in machine snapshots that record the reason as text.
pub const BUILD_LIMIT_WAIT: &str = "waits for shared build cores";
/// Identifies a build-slot wait in snapshots, which also use `Trees` for ticket-tree waits.
pub const BUILD_SLOT_WAIT: &str = "waits for a build slot";
/// Identifies a backlog that is blocking starts in machine snapshots.
pub const BUILD_QUEUE_WAIT: &str = "waits for the build queue";
/// Identifies a backlog recovery wait in machine snapshots.
pub const BUILD_QUEUE_RECOVERY_WAIT: &str = "waits for a healthy build queue";
/// Identifies an adaptive resource-pool drain pause in machine snapshots.
pub const RESOURCE_DRAIN_WAIT: &str = "builds to drain below";
/// Identifies the pause between build-ticket handoffs (`RAMP_SECONDS`) in machine snapshots.
pub const BUILD_RAMP_WAIT: &str = "waits for the next build-ticket handoff";
/// At 90% CPU, an 18-core host has about two cores left. On that host the queue often
/// reached two minutes with much more headroom, while grants were still counted in full.
const BACKLOG_BUSY_PERCENT: u32 = 90;
const INITIAL_BUILD_TICKETS: u32 = 3;
// Build commands overlap in bursts. At 2.0 shared cores per ticket, three concurrent heavy
// client builds on a six-shared-core host drove 13+ queued cores and 3+ GiB of swap, stretching
// single landings past the interval between staging commits. At 2.5, a burst of ten bug
// reports put 8 build tickets on an idle 20-core Mac before its builds began. CPU then sat at
// 100% with 29 cores queued, commands waited ten minutes for cores and tip verification
// stalled behind them. That burst came from computing the limit on an idle host; the 150 s ramp
// below and shedding a machine held over twice its limit now stop it, so this figure only sets
// the steady state. At 3.0, jarvis (11 shared cores) held 3 build tickets, and over ten days
// from 2026-11-22 the limit was why it started no ticket in 141 of the 157 hours that had ready
// work. With 2 to 6 workers busy its CPU averaged about 70% whatever the count: a command
// reserves up to 7 cores but uses about 2. At 4 to 6 workers, checks ran 1.18 times as long as
// at 2, queueing for cores cost a ticket about 2 minutes, and the median tip round stayed at 13
// to 16 minutes. At 2.2, an 11-core host holds 5, and a 6-core host still holds 2: multivac
// already averages 79% CPU and 5 to 7 GB of swap with 2.
//
// The cores divided are the shared cores plus the reserved cores (the tip reserve and the
// express lane's) whose owners have no work, which agents may borrow
// (`DispatchPressure::idle_reserve_cores`). On 2026-12-14 cygnus, which keeps a large tip
// reserve, held 3 build tickets, its limit from the shared cores alone, at 6% CPU while 29
// tickets were ready. The shared cores alone remain the floor, so a busy tip round keeps its
// cores. The limit falls back to that floor when a tip round claims its reserve, so shedding
// does not count from the current limit alone: each build ticket carries the limit it was
// handed out under (`HeldBuild::limit`), and a machine sheds only above twice the larger of
// the current limit and those (`BuildHoldings::shed_limit`). A tip round therefore never sheds
// work in progress that an idle reserve let in.
const SHARED_CORES_PER_BUILD_TICKET: f64 = 2.2;
// A worker reads its ticket for a few minutes before its first build, so the queue a build
// ticket adds shows up late. 150 s between handoffs after the first three gives the host's
// measurements more time to catch up than the earlier 90 s did.
const RAMP_SECONDS: u32 = 150;
const BUILD_WAIT_SECONDS: f64 = 30.0;
const RECOVERY_SECONDS: f64 = 90.0;

/// Watch the queue independently of available workers. A short drop in wait time does not
/// let more build tickets into a queue that is only starting to drain.
#[derive(Default)]
pub struct QueueRecovery {
    until: Option<Timestamp>,
}

impl QueueRecovery {
    pub fn observe(&mut self, now: Timestamp, waited: f64) -> u32 {
        if waited >= BUILD_WAIT_SECONDS {
            self.until = Some(now.plus_seconds(RECOVERY_SECONDS));
        }
        self.until
            .map_or(0, |deadline| deadline.seconds_since(now).ceil() as u32)
    }
}

/// Capacity observed by the machine just before asking for another handoff.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DispatchPressure {
    /// Total build slots, including the slot reserved for landing trees.
    #[serde(default)]
    pub build_slots: u32,
    /// Slots available for ordinary ticket builds, including reclaimable ones.
    #[serde(default)]
    pub build_slots_free: u32,
    /// Scheduler cores shared with agent work. Carries the reading on lane successor requests,
    /// which do not include a `MachineFree`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_cores: Option<u32>,
    /// Reserved cores (the tip reserve and the express lane's) whose owners have no work now,
    /// which agents may borrow. They raise the build-ticket limit above what the shared cores
    /// alone give. Older daemons send none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_reserve_cores: Option<u32>,
    /// Actual free space on the filesystem holding the worktrees, in GiB.
    pub free_gb: Option<u64>,
    /// The most disk one build tree may use, in decimal GB. A daemon reports it only when it can
    /// also give a staging verification a build slot past the configured ones, so the hub never
    /// starts one on an older daemon, where its first build would wait for a slot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tree_ceiling_gb: Option<u32>,
    /// Tickets whose leased trees already occupy a slot, including builds in progress.
    /// Daemons that report counts alone may temporarily leave fewer slots available for handoff.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub slot_holders: BTreeSet<TicketId>,
    /// Seconds until a healthy build queue can admit more build tickets.
    pub recovery_seconds: u32,
    /// The oldest wait for a ticket command at the time of the observation.
    pub queue_seconds: u32,
    /// Recent measured utilization of all logical cores, including work outside Ignite.
    /// Older daemons and hosts without a fresh reading still use the wait alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpu_percent: Option<u32>,
    /// Output directories from the machine's build manifests.
    pub outputs: Vec<String>,
    /// Populated outputs in each available worktree.
    pub free_trees: Vec<Vec<String>>,
    /// Populated outputs in each leased worktree. An empty list describes a cold lease.
    pub leased: BTreeMap<TicketId, Vec<String>>,
}

impl DispatchPressure {
    pub fn queue_backlogged(&self) -> bool {
        self.queue_seconds >= BACKLOG_SECONDS
            && self
                .cpu_percent
                .is_none_or(|busy| busy >= BACKLOG_BUSY_PERCENT)
    }

    /// Whether the free disk is larger than the most one build tree may use, so that one tree
    /// past the configured build slots still fits. `false` when either is unknown.
    fn fits_another_tree(&self) -> bool {
        self.free_gb
            .zip(self.tree_ceiling_gb)
            .is_some_and(|(free, ceiling)| {
                free.saturating_mul(BYTES_PER_GIB) > u64::from(ceiling) * BYTES_PER_GB
            })
    }

    pub fn backlog_reason(&self) -> String {
        format!(
            "{BUILD_QUEUE_WAIT}: ticket commands have waited {} s for cores",
            self.queue_seconds
        )
    }
}

/// Whether a build output directory is beside one of the ticket's files.
pub fn wants_output(output: &str, files: &[String]) -> bool {
    let parent = output.rsplit_once('/').map_or("", |(parent, _)| parent);
    let within = |path: &str, dir: &str| {
        dir.is_empty()
            || path
                .strip_prefix(dir)
                .is_some_and(|rest| rest.starts_with('/'))
    };
    files
        .iter()
        .any(|file| within(file, parent) && !within(file, output))
}

/// Estimates build work from expected cores and Rust paths.
///
/// Tickets without paths count as build work because their build requirements are unknown.
/// Bug reports often omit paths before triage and still need to compile their fixes.
pub fn likely_compiles(cores: f64, files: &[String]) -> bool {
    files.is_empty()
        || cores >= COMPILES_FROM_CORES
        || files.iter().any(|file| {
            let path = std::path::Path::new(file);
            path.extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("rs"))
                || path.file_name().is_some_and(|name| name == "Cargo.toml")
        })
}

/// Reasons a handoff is waiting, with the first condition as the primary block.
pub struct HandoffWait {
    pub reason: String,
    pub block: Option<StartBlock>,
}

impl From<String> for HandoffWait {
    fn from(reason: String) -> Self {
        Self {
            reason,
            block: None,
        }
    }
}

/// Whether `ticket` may use the build slot reserved while `master` is held back: a regression,
/// tip blocker, justiciar, incident, nightly audit, or (while `master` is held back) a P0 ticket
/// of the active top-weight epic.
pub fn uses_stall_slot(ticket: &ReadyTicket, master_held: bool) -> bool {
    ticket.holds_tip
        || ticket.kind == TicketKind::Regression
        || ticket.nightly_audit
        || ticket
            .labels
            .iter()
            .any(|label| label == JUSTICIAR || label == INCIDENT_LABEL)
        || (master_held && ticket.top_epic_p0)
}

/// Whether the active release train waits for `ticket`: a `train-repair` ticket holds the tip
/// only while its train is verifying or repairing and still needs the repair.
fn repairs_active_train(ticket: &ReadyTicket) -> bool {
    ticket.holds_tip
        && ticket
            .labels
            .iter()
            .any(|label| label == TRAIN_REPAIR_LABEL)
}

/// The capacity left after counting tickets already reserved or running.
#[derive(Clone)]
pub struct Budget<'a> {
    pressure: &'a DispatchPressure,
    pending_slots: u32,
    heavy: u32,
    build_limit: Option<u32>,
    latest_heavy: Option<Timestamp>,
    now: Timestamp,
    /// True while `master` is held back by a regression, incident, justiciar, or freeze ticket
    /// that this machine can use, keeping one build slot free for stall-priority work.
    stall_reserve: bool,
    /// Ready dependencies of a top epic's active P0 acceptance verification. Only the
    /// competitive queue can lend them a slot after trying recovery work.
    verification_blockers: BTreeSet<TicketId>,
    /// Whether the machine already holds a request to verify a staging failure that needs a
    /// build slot. Only one such ticket may go past the configured slots.
    holds_staging_verification: bool,
}

impl<'a> Budget<'a> {
    pub fn new(
        pressure: Option<&'a DispatchPressure>,
        admit_cores: Option<f64>,
        now: Timestamp,
    ) -> Self {
        static UNREPORTED: LazyLock<DispatchPressure> = LazyLock::new(DispatchPressure::default);
        let pressure = pressure.unwrap_or(&UNREPORTED);
        let idle_reserve = f64::from(pressure.idle_reserve_cores.unwrap_or(0));
        let build_limit = admit_cores
            .or_else(|| pressure.shared_cores.map(f64::from))
            .map(|cores| {
                (((cores + idle_reserve) / SHARED_CORES_PER_BUILD_TICKET).floor() as u32).max(1)
            });
        Self {
            pressure,
            pending_slots: 0,
            heavy: 0,
            build_limit,
            latest_heavy: None,
            now,
            stall_reserve: false,
            verification_blockers: BTreeSet::new(),
            holds_staging_verification: false,
        }
    }

    /// Reserves one build slot on this machine while `master` is held back by a ticket this
    /// machine can use.
    #[must_use]
    pub fn with_stall_reserve(mut self, reserve: bool) -> Self {
        self.stall_reserve = reserve;
        self
    }

    #[must_use]
    pub fn with_verification_blockers(mut self, blockers: BTreeSet<TicketId>) -> Self {
        self.verification_blockers = blockers;
        self
    }

    fn at_reserve(&self) -> bool {
        self.stall_reserve
            && (self
                .build_limit
                .is_some_and(|limit| self.heavy >= limit.saturating_sub(1))
                || (self.pressure.build_slots > 0 && self.free_build_slots() <= 1))
    }

    /// Try these tickets last when they need the reserve. They still have to pass every
    /// ordinary pressure check against the full limit, including the handoff ramp.
    pub fn borrows_stall_slot(&self, ticket: &ReadyTicket) -> bool {
        self.at_reserve()
            && ticket.needs_build_slot
            && self.verification_blockers.contains(&ticket.id)
            && ticket.allocation == crate::shares::DEFAULT_TICKET_ALLOCATION
            && !uses_stall_slot(ticket, true)
    }

    /// An occupied slot counts as build work even when the ticket was expected to be light.
    /// The daemon's free slot count already accounts for it. A `staging_verification` that may
    /// go past the configured slots leaves the free ones to other tickets. Returns whether the
    /// ticket counts as a build ticket against [`Budget::build_limit`].
    pub fn hold(
        &mut self,
        ticket: &TicketId,
        needs_build_slot: bool,
        staging_verification: bool,
        since: Option<Timestamp>,
    ) -> bool {
        let occupies_slot = self.pressure.slot_holders.contains(ticket);
        let past_slots = staging_verification && self.verification_slot_open();
        if occupies_slot || needs_build_slot {
            self.heavy += 1;
            self.latest_heavy = self.latest_heavy.max(since);
            if !occupies_slot && !past_slots {
                self.pending_slots = self.pending_slots.saturating_add(1);
            }
            self.holds_staging_verification |= staging_verification;
        }
        occupies_slot || needs_build_slot
    }

    /// How many build tickets the machine may hold: one per `SHARED_CORES_PER_BUILD_TICKET` of
    /// its shared cores and idle reserved cores, or `None` when it reported no cores.
    pub fn build_limit(&self) -> Option<u32> {
        self.build_limit
    }

    /// Whether a request to verify a staging failure may start past the configured build slots:
    /// the machine holds no other one, and its free disk is larger than its tree ceiling.
    fn verification_slot_open(&self) -> bool {
        !self.holds_staging_verification && self.pressure.fits_another_tree()
    }

    fn free_build_slots(&self) -> u32 {
        self.pressure
            .build_slots_free
            .saturating_sub(self.pending_slots)
    }

    /// How many ordinary build handoffs disk and shared cores have room for.
    pub fn free_build_handoffs(&self) -> u32 {
        let reserved = u32::from(self.stall_reserve);
        let slots = self.free_build_slots().saturating_sub(reserved);
        let limit = self.build_limit.map_or(u32::MAX, |limit| {
            limit.saturating_sub(reserved).saturating_sub(self.heavy)
        });
        slots.min(limit)
    }

    /// Explanation when `ticket` took the build slot reserved while `master` is held back,
    /// because ordinary build tickets would have been blocked by the build limit or last slot.
    pub fn reserved_slot_note(&self, ticket: &ReadyTicket, machine: &str) -> Option<String> {
        if !self.at_reserve()
            || !ticket.needs_build_slot
            || !(uses_stall_slot(ticket, true) || self.borrows_stall_slot(ticket))
        {
            return None;
        }
        let mut details = Vec::new();
        if let Some(limit) = self.build_limit {
            details.push(format!("{} build tickets held, limit {limit}", self.heavy));
        }
        if self.pressure.build_slots > 0 {
            details.push(format!(
                "{} of {} build slots free",
                self.free_build_slots(),
                self.pressure.build_slots
            ));
        }
        Some(format!(
            "Used the reserved stall build slot on {machine} ({}).",
            details.join("; ")
        ))
    }

    /// All pressure conditions keeping a ticket ready, in admission order.
    pub fn blocked(&self, ticket: &ReadyTicket, machine: &str) -> Option<HandoffWait> {
        if ticket.labels.iter().any(|label| label == JUSTICIAR) {
            // Emergency work can restore space itself.
            return None;
        }
        let stall_priority = uses_stall_slot(ticket, self.stall_reserve);
        let reserve = self.stall_reserve && !self.borrows_stall_slot(ticket);
        let mut waits = Vec::new();
        let build = ticket.needs_build_slot;
        // A finished cloud landing waits for the short check run of a staging verification, so
        // one may start without a free slot. The other waits below still apply to it.
        let past_slots = ticket.baseline_verification && self.verification_slot_open();
        if build && !past_slots {
            let total = self.pressure.build_slots;
            if self.free_build_slots() == 0 {
                waits.push(HandoffWait {
                    block: Some(StartBlock::Trees),
                    reason: format!(
                        "{BUILD_SLOT_WAIT} on {machine}: no slot available to tickets ({total} configured)"
                    ),
                });
            } else if !stall_priority && reserve && self.free_build_slots() <= 1 {
                waits.push(HandoffWait {
                    block: Some(StartBlock::Trees),
                    reason: format!(
                        "{BUILD_SLOT_WAIT} on {machine}: 1 slot reserved while master is held back ({total} configured)"
                    ),
                });
            }
        }
        if ticket.kind == TicketKind::Regression || repairs_active_train(ticket) {
            // Regressions and the active train's repair bypass pacing and build-ticket limits
            // once a physical slot is free. The limit falls while a tip round holds the reserved
            // cores, so a machine can hold several tickets over it: on 2026-12-23 upkeep freed a
            // slot on jarvis for a train's repair, and the limit still refused the repair there.
        } else if stall_priority {
            if build
                && let Some(limit) = self.build_limit
                && self.heavy > limit
            {
                waits.push(pacing(format!(
                    "{BUILD_LIMIT_WAIT} on {machine}: {} build tickets held, limit {limit}",
                    self.heavy
                )));
            }
        } else if urgent(ticket.allocation) {
            self.urgent_waits(build, reserve, machine, &mut waits);
        } else {
            self.pacing_waits(build, reserve, machine, &mut waits);
        }

        let mut waits = waits.into_iter();
        let mut first = waits.next()?;
        first.reason = format!("{} {}", ticket.id, first.reason);
        for wait in waits {
            first.reason.push_str(" · ");
            first.reason.push_str(&wait.reason);
        }
        Some(first)
    }

    /// The waits of an urgent ticket ([`crate::shares::URGENT_TICKET_ALLOCATION`]). It may hold
    /// one build ticket over the ordinary limit, so that a machine already at its limit still
    /// takes it in the next dispatch round, and it skips the recovery wait and the pause between
    /// build-ticket handoffs. A backlogged queue still stops it, and it never takes the build
    /// slot kept while `master` is held back: the work holding `master` back goes first.
    fn urgent_waits(
        &self,
        build: bool,
        reserve: bool,
        machine: &str,
        waits: &mut Vec<HandoffWait>,
    ) {
        if self.pressure.queue_backlogged() {
            waits.push(pacing(self.pressure.backlog_reason()));
        }
        if build && let Some(limit) = self.build_limit {
            let urgent_limit = limit.saturating_sub(u32::from(reserve)) + 1;
            if self.heavy >= urgent_limit {
                waits.push(pacing(format!(
                    "{BUILD_LIMIT_WAIT} on {machine}: {} build tickets held, limit {limit} \
                     and 1 more for allocation {URGENT_TICKET_ALLOCATION}",
                    self.heavy
                )));
            }
        }
    }

    fn pacing_waits(
        &self,
        build: bool,
        reserve: bool,
        machine: &str,
        waits: &mut Vec<HandoffWait>,
    ) {
        if self.pressure.queue_backlogged() {
            waits.push(pacing(self.pressure.backlog_reason()));
        }
        if !build {
            return;
        }
        if let Some(limit) = self.build_limit {
            let ordinary_limit = if reserve {
                limit.saturating_sub(1)
            } else {
                limit
            };
            if self.heavy >= ordinary_limit {
                let note = if reserve {
                    " (1 slot reserved while master is held back)"
                } else {
                    ""
                };
                waits.push(pacing(format!(
                    "{BUILD_LIMIT_WAIT} on {machine}: {} build tickets held, limit {limit}{note}",
                    self.heavy
                )));
            }
        }
        if self.pressure.recovery_seconds > 0 {
            let seconds = self.pressure.recovery_seconds;
            waits.push(pacing(format!(
                "{BUILD_QUEUE_RECOVERY_WAIT}: rechecking each round, up to {seconds} s \
                 of recovery left once waits subside"
            )));
        }
        if self.heavy >= INITIAL_BUILD_TICKETS
            && let Some(latest) = self.latest_heavy
        {
            let remaining = f64::from(RAMP_SECONDS) - self.now.seconds_since(latest).max(0.0);
            if remaining > 0.0 {
                waits.push(pacing(format!("{BUILD_RAMP_WAIT} in {remaining:.0} s")));
            }
        }
    }
}

fn pacing(reason: String) -> HandoffWait {
    HandoffWait {
        reason,
        block: Some(StartBlock::Pacing),
    }
}

/// The middle band keeps the previous decision. Missing service must not
/// leave a quiet resource paused forever.
pub fn drain_paused(was_paused: bool, minutes: Option<f64>) -> bool {
    minutes.is_some_and(|m| m > 30. || (was_paused && m >= 15.))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_queue_only_blocks_ordinary_handoffs_when_the_host_is_busy_or_unmeasured() {
        let mut pressure = DispatchPressure {
            queue_seconds: BACKLOG_SECONDS - 1,
            cpu_percent: Some(100),
            ..DispatchPressure::default()
        };
        assert!(!pressure.queue_backlogged());

        pressure.queue_seconds = BACKLOG_SECONDS;
        pressure.cpu_percent = Some(89);
        assert!(!pressure.queue_backlogged());
        pressure.cpu_percent = Some(90);
        assert!(pressure.queue_backlogged());

        let mut old_sample = serde_json::to_value(&pressure).unwrap();
        old_sample.as_object_mut().unwrap().remove("cpu_percent");
        let old_pressure: DispatchPressure = serde_json::from_value(old_sample).unwrap();
        assert!(old_pressure.queue_backlogged());
    }

    #[test]
    fn a_ticket_that_names_no_files_counts_as_build_work() {
        assert!(likely_compiles(0.0, &[]));
        assert!(!likely_compiles(0.0, &["docs/guide.md".to_owned()]));
        assert!(likely_compiles(0.0, &["src/lib.rs".to_owned()]));
    }

    #[test]
    fn a_new_long_wait_restarts_the_recovery_interval() {
        let mut queue = QueueRecovery::default();
        let start = Timestamp::EPOCH;
        assert_eq!(queue.observe(start, 29.0), 0);
        assert_eq!(queue.observe(start, 30.0), 90);
        assert_eq!(queue.observe(start.plus_seconds(89.0), 0.0), 1);
        assert_eq!(queue.observe(start.plus_seconds(89.0), 32.0), 90);
        assert_eq!(queue.observe(start.plus_seconds(90.0), 0.0), 89);
        assert_eq!(queue.observe(start.plus_seconds(179.0), 0.0), 0);
    }
}
