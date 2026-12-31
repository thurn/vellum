//! Dispatch order: which ready ticket the hub offers a machine that has a worker free, and which
//! of its idle workers gets it.
//!
//! The hub answers with the first ticket, in this order, that the machine can take:
//!
//! 1. A ticket labeled `justiciar`, which the integrator's judge files to report a fault in the
//!    system itself. Like a regression, it skips the test of expected cores. Then:
//! 2. An open regression ticket. It skips the test of expected cores.
//! 3. A ready ticket with finished saved work: a reverted landing, or a saved branch whose
//!    landing gate has already run. All that is left is landing it, and a branch left waiting
//!    goes stale against every other landing, so it is offered whatever its group's share. An
//!    allocation of zero or a `--max-workers` cap stops an epic's new work, but not this. The
//!    highest [`resume_weight`] goes first: the ticket's own allocation when it has one,
//!    otherwise its group's weight. This tier mixes groups, and an epic's child rarely has an
//!    allocation of its own, so ordering by ticket allocation alone put a heavy epic's finished
//!    work behind every standalone ticket with one. When a landings freeze ended, that kept the
//!    top epic's chain waiting for hours behind sustaining work.
//! 4. An improvement ticket, when improvements are under their share
//!    ([`crate::shares::improvements_due`]). The largest saving goes first, taking the three
//!    units in turn.
//! 5. An urgent ticket ([`crate::shares::urgent`]) in no weighted epic, longest ready first,
//!    while few enough of the working sessions hold one ([`crate::shares::urgent_ahead`]). The
//!    hub marks these tickets in [`ReadyTicket::ahead_since`]. In step 6 alone, an urgent
//!    ticket of the general pool waited for that pool's turn, which is late when the epics
//!    weigh thousands of times more. An urgent child of an epic is only ordered in its epic.
//! 6. A ready ticket from the group furthest below its allocation of workers
//!    ([`crate::shares::epic_order`]). Within a group, saved work that never reached a gate
//!    ([`SavedWork::Unfinished`]) goes first, then the highest ticket allocation, then the
//!    longest chain of tickets waiting behind it, then the oldest. Unfinished saved work once
//!    went in step 3, ahead of all new work. Then the saved branches of a weight-1 pool that
//!    only fills idle slots stood ahead of fresh bug reports in a pool of weight 1000 for
//!    about an hour and a half, until the vizier deferred them by hand. In its group's place,
//!    it still goes before its own group's new work and that of every group behind it.
//!
//! A machine can take a ticket when it has a free ticket tree, an idle worker that suits the
//! ticket (the machine and provider satisfy its pins and the worker runs the model of the
//! `tier:` label), room for the ticket's expected cores ([`room`]), the required operating
//! system and check families, and every capability the ticket needs ([`crate::needs`]).
//! Among suitable workers, the one whose last ticket shared the most files gets it; dispatch
//! never waits for a particular worker. Everything here is a pure function of its arguments, so
//! the same snapshot always gives the same answer.

use std::cmp::Ordering;

use crate::admission;
use crate::config::Os;
use crate::ids::{SessionId, TicketId};
use crate::manifest::Platforms;
use crate::needs::{Capability, Need};
use crate::pins::Pins;
use crate::protocol::hub::{IdleWorker, MachineFree};
use crate::shares::{Group, Unit};
use crate::time::Timestamp;

/// The label of a ticket filed by the justiciar, which goes before every other ticket.
pub const JUSTICIAR: &str = "justiciar";

/// What kind of work a ready ticket is, which sets its place in the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TicketKind {
    Regression,
    Improvement,
    Ordinary,
}

/// A ready ticket as dispatch sees it.
// Each flag is an independent fact about the ticket that a different dispatch rule reads, so
// no two of them combine into one state.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Debug, PartialEq)]
pub struct ReadyTicket {
    pub id: TicketId,
    pub kind: TicketKind,
    /// A repair that tip verification reported as blocking an unfinished tip.
    pub holds_tip: bool,
    /// Work that the active release train waits for: its repair, or the ticket that must resolve
    /// a conflicting exclusion. It may start over the build-ticket limit when a slot is free.
    pub repairs_train: bool,
    /// A P0 ticket under the active top-weight epic, which may use the stall build slot while
    /// `master` is held back.
    pub top_epic_p0: bool,
    /// A request from a cloud landing to confirm a check failure at staging (its metadata
    /// carries `baseline_verification`). A checks-only machine takes one, as it takes a ticket
    /// that holds `master` back.
    pub baseline_verification: bool,
    /// A nightly audit ticket with a civil-night deadline.
    pub nightly_audit: bool,
    /// The committed work the ticket already has to finish and land.
    pub saved_work: SavedWork,
    /// The group it shares workers in ([`crate::shares::group_of`]).
    pub epic: Group,
    /// The ticket weight within its pool.
    pub allocation: u32,
    /// Its group's weight (the epic's allocation of workers, or the weight of the general or
    /// source pool), when the ticket has no allocation of its own; `None` when it has one.
    /// Saved work, which mixes groups, is ordered by [`resume_weight`].
    pub inherited_weight: Option<u32>,
    /// When the ticket last became ready, if it is an urgent ticket that goes ahead of every
    /// group's share now; `None` when it waits for its group's turn.
    pub ahead_since: Option<Timestamp>,
    /// The longest chain of tickets waiting behind it.
    pub chain: u32,
    pub created_at: Timestamp,
    pub labels: Vec<String>,
    /// Expected cores while in progress ([`admission::expected_cores`]).
    pub expected_cores: f64,
    /// Whether this ticket is expected to occupy a managed build slot.
    pub needs_build_slot: bool,
    /// The check families the worker must be able to run.
    pub families: Vec<RequiredFamily>,
    /// Whether [`Self::families`] came from an active regression or structured check-repair data
    /// rather than path inference. When true, even the cloud must run every family in
    /// [`Self::families`] instead of deferring unavailable families to tip verification.
    pub explicit_families: bool,
    /// The files it names, and for a check repair the test files its check names identify
    /// (such as `tools/tests/test_x.py` in `pytest:tools/tests/test_x.py::test_y`).
    pub files: Vec<String>,
    /// The files its saved branch changes, which an earlier release recorded. Cloud dispatch
    /// checks them against `[pool.cloud] refuse_paths` as it checks [`Self::files`], since the
    /// next worker must check and land that work whatever the ticket's text names.
    pub saved_files: Vec<String>,
    /// An improvement ticket's estimated saving per week.
    pub saving: Option<(Unit, f64)>,
    pub pins: Pins,
    pub needs_os: Option<Os>,
    /// The capabilities the ticket needs, each with its source ([`crate::needs`]). A machine
    /// that does not offer one of them is never offered the ticket.
    pub needs: Vec<Need>,
    /// Whether the ticket's work is a long run in the machine's batch class
    /// ([`crate::placement::is_batch`]), which placement spreads across machines.
    pub batch: bool,
}

/// The committed work a ready ticket already has, which dispatch offers ahead of new work.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum SavedWork {
    /// No saved branch and no reverted landing.
    #[default]
    None,
    /// A release saved its branch before any landing gate ran on it. Offered in its group's
    /// place, ahead of that group's new work.
    Unfinished,
    /// The work is finished and what is left is landing it: tip verification reverted its
    /// landing, or a landing gate has run on its saved branch. Offered even when its group is
    /// not in the epic order.
    Finished,
}

/// A check family needed by a ticket and the systems that can run it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RequiredFamily {
    pub name: String,
    pub platforms: Platforms,
}

/// Whether a machine with `os` and the check `families` runs every family in `required`. An
/// empty machine family list represents every family supported on its OS.
pub fn families_fit(required: &[RequiredFamily], os: Os, families: &[String]) -> bool {
    required.iter().all(|required| {
        required.platforms.supports(os)
            && (families.is_empty() || families.contains(&required.name))
    })
}

/// A shared slice label on adjacent siblings declares a common rollback
/// boundary. The hub also checks the artifacts, readied worker and active
/// claims before it offers any companion to a worker.
pub const MAX_BUNDLE: usize = 4;

/// A bundle lists every commit owner, beginning with the claimed task.
/// Paths are the proposed files on claim and the changed files on landing.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SliceMember {
    pub ticket: TicketId,
    pub files: Vec<String>,
}

/// A bundle is one complete ordered sequence of distinct, nonempty commits.
/// Any unexpected path or additional migration needs its own ordinary gate.
pub fn valid_bundle(
    expected: &[SliceMember],
    actual: &[SliceMember],
    commits: &[crate::ids::Commit],
    files: &[String],
) -> bool {
    let n = expected.len();
    (2..=MAX_BUNDLE).contains(&n)
        && actual.len() == n
        && commits.len() == n
        && commits
            .iter()
            .enumerate()
            .all(|(i, c)| !commits[..i].contains(c))
        && expected.iter().zip(actual).all(|(planned, landed)| {
            planned.ticket == landed.ticket
                && !landed.files.is_empty()
                && landed.files.iter().all(|path| {
                    slice_path(path) && planned.files.contains(path) && files.contains(path)
                })
        })
        && files
            .iter()
            .all(|path| actual.iter().any(|m| m.files.contains(path)))
        // Two commits that touch one file cannot be reverted independently.
        && actual.iter().enumerate().all(|(i, member)| {
            actual[..i]
                .iter()
                .all(|earlier| member.files.iter().all(|path| !earlier.files.contains(path)))
        })
}

pub fn slice_path(path: &str) -> bool {
    let leaf = path.rsplit('/').next().unwrap_or_default();
    !matches!(
        leaf,
        "Cargo.toml" | "Cargo.lock" | "ignite.toml" | "lib.rs" | "mod.rs" | "build.rs"
    ) && !std::path::Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("sql"))
        && !path.split('/').any(|part| {
            matches!(
                part,
                "migrations" | "schema" | "protocol" | "api" | "interfaces"
            )
        })
}

impl ReadyTicket {
    /// A single nonempty slice is the planner's opt-in. A migration or
    /// shared interface always needs its own gate. A baseline verification
    /// answers one cloud landing in the checks-only slot, so it never joins a
    /// bundle of ordinary work.
    pub fn slice(&self) -> Option<&str> {
        let mut names = self.labels.iter().filter_map(|s| s.strip_prefix("slice:"));
        let name = names.next()?;
        let safe = !name.trim().is_empty()
            && names.next().is_none()
            && self.kind == TicketKind::Ordinary
            && !self.holds_tip
            && !self.baseline_verification
            && self.saved_work == SavedWork::None
            && self.saved_files.is_empty()
            && self.pins.machine.is_none()
            && self.pins.provider.is_none()
            // A reservation is fleet policy, not a choice about this ticket, so it alone does
            // not end slicing. `adjacent_in_slice` keeps a bundle's reservations alike.
            && self.pins.excluded.len() == self.pins.reserved.len()
            && self.pins.refused.is_empty()
            && self.id.parent().is_some()
            && !self.explicit_families
            && !self.files.is_empty()
            && self.files.iter().all(|p| slice_path(p))
            && !self.labels.iter().any(|l| {
                matches!(
                    l.as_str(),
                    JUSTICIAR
                        | "migration"
                        | "shared-interface"
                        | "interface"
                        | "audit"
                        | "regression"
                )
            });
        safe.then_some(name)
    }

    pub fn adjacent_in_slice(&self, other: &Self) -> bool {
        let number = |t: &Self| t.id.as_str().rsplit_once('.')?.1.parse::<u32>().ok();
        self.slice().is_some_and(|name| other.slice() == Some(name))
            && self.id.parent() == other.id.parent()
            && number(self)
                .and_then(|n| n.checked_add(1))
                .is_some_and(|next| number(other) == Some(next))
            && self.allocation > 0
            && other.allocation > 0
            && other.expected_cores <= self.expected_cores
            && self.families == other.families
            && self.pins.reserved == other.pins.reserved
            && other
                .needs
                .iter()
                .all(|n| self.needs.iter().any(|m| n.capability == m.capability))
            && self.epic == other.epic
            && self.needs_os == other.needs_os
            && self.needs_build_slot == other.needs_build_slot
            && ["tier:", "effort:", "lane:"]
                .into_iter()
                .all(|kind| label(&self.labels, kind) == label(&other.labels, kind))
    }

    /// Whether the worker itself must run [`Self::families`] rather than deferring unavailable
    /// families to tip verification: true for active regressions and explicit check repairs.
    pub fn must_run_families(&self) -> bool {
        self.kind == TicketKind::Regression || self.explicit_families
    }

    /// An empty machine family list represents every family supported on its OS.
    pub fn families_fit(&self, os: Os, families: &[String]) -> bool {
        families_fit(&self.families, os, families)
    }

    pub fn platform_fits(&self, os: Os, families: &[String]) -> bool {
        self.needs_os.is_none_or(|needed| needed == os) && self.families_fit(os, families)
    }

    /// The first capability the ticket needs that a machine offering `offers` lacks, or `None`
    /// when it offers them all. `None` for `offers` offers every capability.
    pub fn unmet_need(&self, offers: Option<&[String]>) -> Option<&Capability> {
        let offers = offers?;
        self.needs
            .iter()
            .map(|need| &need.capability)
            .find(|capability| !offers.iter().any(|offer| offer == capability.as_str()))
    }
}

/// A ticket and the idle worker it goes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Handoff {
    pub ticket: TicketId,
    pub session: SessionId,
}

/// The value of the first label with `prefix` (`tier:`, `lane:`), if any.
pub fn label<'a>(labels: &'a [String], prefix: &str) -> Option<&'a str> {
    labels.iter().find_map(|l| l.strip_prefix(prefix))
}

/// Within a group: allocation, then the longest chain behind, then the oldest, then the ID so that
/// the order is total.
fn queue_order(a: &ReadyTicket, b: &ReadyTicket) -> Ordering {
    b.allocation
        .cmp(&a.allocation)
        .then(b.chain.cmp(&a.chain))
        .then(a.created_at.cmp(&b.created_at))
        .then(a.id.cmp(&b.id))
}

/// The weight that orders a ticket among those with saved work: its own allocation when it has
/// one, otherwise its group's weight ([`ReadyTicket::inherited_weight`]).
pub fn resume_weight(ticket: &ReadyTicket) -> u32 {
    ticket.inherited_weight.unwrap_or(ticket.allocation)
}

/// Among saved work: the highest [`resume_weight`], then [`queue_order`].
fn resume_order(a: &ReadyTicket, b: &ReadyTicket) -> Ordering {
    resume_weight(b)
        .cmp(&resume_weight(a))
        .then_with(|| queue_order(a, b))
}

/// Whether `worker`, on the machine `free` describes, can work `ticket`: its machine and app
/// satisfy its pins, and its app runs the model the `tier:` label names.
pub fn suits(free: &MachineFree, worker: &IdleWorker, ticket: &ReadyTicket) -> bool {
    let tier = label(&ticket.labels, "tier:").is_none_or(|t| worker.models.iter().any(|m| m == t));
    let machine = free.name.as_deref().unwrap_or(free.machine.as_str());
    tier && ticket.pins.admits_machine(machine) && ticket.pins.admits_provider(&worker.app)
}

/// The cores a machine has room for, which a ticket's expected cores must fit in: its
/// `admit_cores` less `in_progress`, the expected cores of each ticket in progress on it or
/// reserved for it ([`admission::free_cores`]). A machine that sends no `admit_cores` has room
/// for its `free_cores`, the scheduler's free cores at the moment it asked.
///
/// The scheduler's momentary figure is not the test, because every heavy command already waits
/// for cores in the scheduler, and a new ticket uses almost none while its worker reads the
/// ticket and the code.
pub fn room(free: &MachineFree, in_progress: &[f64]) -> f64 {
    free.admit_cores.map_or(free.free_cores, |admit| {
        admission::free_cores(admit, in_progress)
    })
}

/// Whether the machine has the operating system and check families the ticket requires, and
/// offers every capability it needs.
pub fn platform_fits(free: &MachineFree, ticket: &ReadyTicket) -> bool {
    os_and_families_fit(free, ticket) && ticket.unmet_need(free.offers.as_deref()).is_none()
}

/// Why the cloud cannot run a ticket based on its operating system, required check families
/// and `[pool.cloud] refuse_paths`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CloudFitRefusal<'a> {
    NeedsOs(Os),
    /// The ticket's text names a file matching `refuse_paths`.
    RefusedPath(&'a str),
    /// The ticket's saved branch changes a file matching `refuse_paths`.
    RefusedSavedPath(&'a str),
    UnfitFamilies(Vec<&'a str>),
}

/// Checks whether a cloud worker running `families` on `os` with `refuse_paths` can take
/// `ticket`, or returns why it cannot.
///
/// Ordinary tickets leave families the container does not run to tip verification (their
/// `platforms` leave Linux out, or `[pool.cloud] skips` names them). Regressions and explicit
/// check repairs must run the families they repair, so the cloud must also offer every required
/// family on `os`. Every ticket is then refused when it needs another operating system, or
/// names or has saved work changing a file matching `refuse_paths`.
///
/// A repair is held to `refuse_paths` too. Seen on 2026-12-06: a pytest regression whose fix
/// had to change a refused fixture went to the cloud because the cloud ran its family, and the
/// cloud's check verb then refused the change, so the worker released it to a fleet machine
/// after almost seven minutes. Paths that only the worker's diff reveals are still left to the
/// cloud's check and landing guard.
pub fn cloud_fit_refusal<'a>(
    ticket: &'a ReadyTicket,
    os: Os,
    families: &[String],
    refuse_paths: &[String],
) -> Option<CloudFitRefusal<'a>> {
    if let Some(needed) = ticket.needs_os
        && needed != os
    {
        return Some(CloudFitRefusal::NeedsOs(needed));
    }
    if ticket.must_run_families() {
        let unfit = unfit_families(ticket, os, families);
        if !unfit.is_empty() {
            return Some(CloudFitRefusal::UnfitFamilies(unfit));
        }
    }
    let refused = |files: &'a [String]| {
        files.iter().find(|file| {
            refuse_paths
                .iter()
                .any(|pattern| crate::inputs::path_matches(pattern, file))
        })
    };
    refused(&ticket.files)
        .map(|file| CloudFitRefusal::RefusedPath(file.as_str()))
        .or_else(|| {
            refused(&ticket.saved_files)
                .map(|file| CloudFitRefusal::RefusedSavedPath(file.as_str()))
        })
}

/// Whether the machine has the operating system and check families the ticket requires.
///
/// For the cloud ([`MachineFree::cloud`]), eligibility follows [`cloud_fit_refusal`], which is
/// shared with manual cloud launch. Fleet machines must run every required family on their OS.
pub fn os_and_families_fit(free: &MachineFree, ticket: &ReadyTicket) -> bool {
    if free.cloud {
        return cloud_fit_refusal(ticket, free.os, &free.families, &free.refuse_paths).is_none();
    }
    ticket.platform_fits(free.os, &free.families)
}

/// The names of the families the ticket requires that a machine running `families` on `os`
/// does not run, in the ticket's order (see [`families_fit`]).
pub fn unfit_families<'a>(ticket: &'a ReadyTicket, os: Os, families: &[String]) -> Vec<&'a str> {
    ticket
        .families
        .iter()
        .filter(|required| !families_fit(std::slice::from_ref(required), os, families))
        .map(|required| required.name.as_str())
        .collect()
}

/// Whether the scheduler admits the ticket's expected core use. Justiciar and regression tickets
/// and tip repairs always fit: they are what frees a busy fleet, and a machine whose builds use
/// every core would otherwise never be offered them. Urgent tickets can also start when
/// expected core use fills the machine, subject to the build-ticket limit enforced by
/// [`crate::dispatch_pressure::Budget::blocked`].
pub fn cores_fit(free: &MachineFree, ticket: &ReadyTicket) -> bool {
    ticket.kind == TicketKind::Regression
        || ticket.holds_tip
        || crate::shares::urgent(ticket.allocation)
        || ticket
            .labels
            .iter()
            .any(|l| l == JUSTICIAR || l == crate::protocol::tickets::INCIDENT_LABEL)
        || admission::fits(free.free_cores, ticket.expected_cores)
}

fn machine_fits(free: &MachineFree, ticket: &ReadyTicket) -> bool {
    free.free_ticket_trees > 0 && platform_fits(free, ticket) && cores_fit(free, ticket)
}

/// The idle worker that gets the ticket: of those that suit it, the one whose last ticket shared
/// the most files with it, then the first listed. `last_files` gives each session's last
/// ticket's files; a session missing from it shares none.
pub fn pick_worker(
    free: &MachineFree,
    ticket: &ReadyTicket,
    last_files: &[(SessionId, Vec<String>)],
    eligible: impl Fn(&IdleWorker) -> bool,
) -> Option<SessionId> {
    let shared = |worker: &IdleWorker| {
        last_files
            .iter()
            .find(|(session, _)| *session == worker.session)
            .map_or(0, |(_, files)| {
                ticket.files.iter().filter(|f| files.contains(f)).count()
            })
    };
    let mut best: Option<(&IdleWorker, usize)> = None;
    for worker in free
        .idle_workers
        .iter()
        .filter(|w| suits(free, w, ticket) && eligible(w))
    {
        let score = shared(worker);
        if best.is_none_or(|(_, top)| score > top) {
            best = Some((worker, score));
        }
    }
    best.map(|(worker, _)| worker.session.clone())
}

/// Improvement tickets in the order the share takes them: the largest saving in `first`, then
/// the largest in the next unit, and so on in turn; tickets with no saving last.
fn improvement_order(ready: &[ReadyTicket], first: Unit) -> Vec<&ReadyTicket> {
    let improvements = ready.iter().filter(|t| {
        t.kind == TicketKind::Improvement
            && t.epic != Group::Source(crate::shares::Source::Improvement)
    });
    let mut by_unit: Vec<Vec<&ReadyTicket>> = Unit::ALL
        .iter()
        .map(|&unit| {
            let mut tickets: Vec<&ReadyTicket> = improvements
                .clone()
                .filter(|t| t.saving.is_some_and(|(u, _)| u == unit))
                .collect();
            tickets.sort_by(|a, b| {
                let amount = |t: &ReadyTicket| t.saving.map_or(0.0, |(_, n)| n);
                amount(b).total_cmp(&amount(a)).then(queue_order(a, b))
            });
            tickets.reverse();
            tickets
        })
        .collect();
    let mut order = Vec::new();
    let mut unit = first;
    while by_unit.iter().any(|tickets| !tickets.is_empty()) {
        let index = Unit::ALL.iter().position(|&u| u == unit).unwrap_or(0);
        if let Some(ticket) = by_unit[index].pop() {
            order.push(ticket);
        }
        unit = unit.next();
    }
    let mut unsaved: Vec<&ReadyTicket> = improvements.filter(|t| t.saving.is_none()).collect();
    unsaved.sort_by(|a, b| queue_order(a, b));
    order.extend(unsaved);
    order
}

/// The first ticket the machine can take, and the worker it goes to, or `None`.
///
/// - `epic_order` is the groups furthest below their share first ([`crate::shares::epic_order`]);
///   a group missing from it (at its cap) gets nothing here.
/// - `improvements` is `None` when improvements are not under their share, and otherwise the
///   unit whose largest saving goes first ([`crate::shares::first_unit`]). Improvement tickets
///   also take their place in their group like any other ticket.
/// - `last_files` gives each idle session's last ticket's files.
pub fn next_for(
    free: &MachineFree,
    ready: &[ReadyTicket],
    epic_order: &[Group],
    improvements: Option<Unit>,
    last_files: &[(SessionId, Vec<String>)],
) -> Option<Handoff> {
    next_for_with(free, ready, epic_order, improvements, last_files, |_, _| {
        true
    })
}

/// Applies the hub's additional worker eligibility rules without changing dispatch order.
pub fn next_for_with(
    free: &MachineFree,
    ready: &[ReadyTicket],
    epic_order: &[Group],
    improvements: Option<Unit>,
    last_files: &[(SessionId, Vec<String>)],
    eligible: impl Fn(&IdleWorker, &ReadyTicket) -> bool,
) -> Option<Handoff> {
    next_ticket_with(free, ready, epic_order, improvements, |ticket| {
        pick_worker(free, ticket, last_files, |worker| eligible(worker, ticket)).map(|session| {
            Handoff {
                ticket: ticket.id.clone(),
                session,
            }
        })
    })
}

/// Select in dispatch order, letting the caller choose either a worker or a provider.
pub fn next_ticket_with<T>(
    free: &MachineFree,
    ready: &[ReadyTicket],
    epic_order: &[Group],
    improvements: Option<Unit>,
    pick: impl Fn(&ReadyTicket) -> Option<T>,
) -> Option<T> {
    eligible_tickets(free, ready, epic_order, improvements).find_map(pick)
}

/// The tickets that fit this machine, in dispatch order before choosing a worker or provider.
pub fn eligible_tickets<'a>(
    free: &'a MachineFree,
    ready: &'a [ReadyTicket],
    epic_order: &[Group],
    improvements: Option<Unit>,
) -> impl Iterator<Item = &'a ReadyTicket> {
    order(ready, epic_order, improvements)
        .into_iter()
        .filter(move |(_, stage)| !free.justiciar_only || *stage == Stage::Justiciar)
        .map(|(ticket, _)| ticket)
        .filter(move |ticket| machine_fits(free, ticket))
}

/// Why a ticket has its place in [`order`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Labeled `justiciar`: a fault in the system itself.
    Justiciar,
    /// An open regression ticket.
    Regression,
    /// A ticket with saved work (a saved branch or a reverted landing): finished work ahead of
    /// all new work, unfinished work ahead of its group's new work in the group's place.
    Resume,
    /// A nightly audit ticket, offered ahead of ordinary epic work so it finishes before morning.
    NightlyAudit,
    /// An improvement ticket, ahead of the groups because improvements are under their share.
    Improvement,
    /// An urgent ticket in no weighted epic, ahead of the groups' shares.
    Urgent,
    /// A ticket in its group's place in the epic order.
    Group,
}

/// Every ticket of `ready` that [`next_for`] could hand off, once each, in the order it tries
/// them, with the reason for each one's place. A ticket whose group is missing from
/// `epic_order` (a group at its `--max-workers` cap) is left out unless an earlier stage takes
/// it. The arguments are those of [`next_for`].
pub fn order<'a>(
    ready: &'a [ReadyTicket],
    epic_order: &[Group],
    improvements: Option<Unit>,
) -> Vec<(&'a ReadyTicket, Stage)> {
    let mut regressions: Vec<&ReadyTicket> = ready
        .iter()
        .filter(|t| t.kind == TicketKind::Regression || t.holds_tip)
        .collect();
    regressions.sort_by(|a, b| {
        b.holds_tip
            .cmp(&a.holds_tip)
            .then_with(|| queue_order(a, b))
    });
    let mut resumed: Vec<&ReadyTicket> = ready
        .iter()
        .filter(|t| {
            t.saved_work != SavedWork::None
                && t.kind != TicketKind::Regression
                && !t.holds_tip
                && t.saved_work == SavedWork::Finished
        })
        .collect();
    resumed.sort_by(|a, b| resume_order(a, b));
    let mut nightly_audits: Vec<&ReadyTicket> = ready
        .iter()
        .filter(|t| {
            t.nightly_audit
                && t.kind != TicketKind::Regression
                && !t.holds_tip
                && t.saved_work != SavedWork::Finished
                && t.allocation > 0
        })
        .collect();
    nightly_audits.sort_by(|a, b| queue_order(a, b));
    let improvements = improvements.map_or_else(Vec::new, |unit| improvement_order(ready, unit));
    let urgent = urgent_order(ready, epic_order);
    let groups = epic_order.iter().flat_map(|group| {
        let mut tickets: Vec<&ReadyTicket> = ready
            .iter()
            .filter(|t| t.kind != TicketKind::Regression && t.epic == *group)
            .collect();
        tickets.sort_by(|a, b| {
            b.saved_work
                .cmp(&a.saved_work)
                .then_with(|| queue_order(a, b))
        });
        tickets
    });
    let mut seen = std::collections::HashSet::new();
    justiciar(ready)
        .into_iter()
        .map(|t| (t, Stage::Justiciar))
        .chain(regressions.into_iter().map(|t| (t, Stage::Regression)))
        .chain(resumed.into_iter().map(|t| (t, Stage::Resume)))
        .chain(nightly_audits.into_iter().map(|t| (t, Stage::NightlyAudit)))
        .chain(improvements.into_iter().map(|t| (t, Stage::Improvement)))
        .chain(urgent.into_iter().map(|t| (t, Stage::Urgent)))
        .chain(groups.map(|t| {
            let stage = if t.saved_work == SavedWork::None {
                Stage::Group
            } else {
                Stage::Resume
            };
            (t, stage)
        }))
        .filter(|(ticket, _)| seen.insert(&ticket.id))
        .collect()
}

/// The urgent tickets that go ahead of the groups' shares, longest ready first. A ticket whose
/// group is missing from `epic_order` is at its cap, which being urgent does not lift.
fn urgent_order<'a>(ready: &'a [ReadyTicket], epic_order: &[Group]) -> Vec<&'a ReadyTicket> {
    let mut urgent: Vec<(Timestamp, &ReadyTicket)> = ready
        .iter()
        .filter(|t| t.kind != TicketKind::Regression && epic_order.contains(&t.epic))
        .filter_map(|t| t.ahead_since.map(|since| (since, t)))
        .collect();
    urgent
        .sort_by(|(a_since, a), (b_since, b)| a_since.cmp(b_since).then_with(|| queue_order(a, b)));
    urgent.into_iter().map(|(_, ticket)| ticket).collect()
}

/// The `justiciar` tickets of `ready`, in queue order.
fn justiciar(ready: &[ReadyTicket]) -> Vec<&ReadyTicket> {
    let mut justiciar: Vec<&ReadyTicket> = ready
        .iter()
        .filter(|t| t.labels.iter().any(|l| l == JUSTICIAR))
        .collect();
    justiciar.sort_by(|a, b| queue_order(a, b));
    justiciar
}

/// The next ticket of a `lane:` chain, for the session that just finished one of its tickets:
/// the first ready ticket with the same `lane:` label in queue order. It goes to that session
/// without clearing it, so it skips the dispatch order.
pub fn chain_next<'a>(lane: &str, ready: &'a [ReadyTicket]) -> Option<&'a ReadyTicket> {
    ready
        .iter()
        .filter(|t| label(&t.labels, "lane:") == Some(lane))
        .min_by(|a, b| queue_order(a, b))
}

#[path = "dispatch_why.rs"]
mod why;
pub use why::{
    MASTER_ONLY, blocker, blocker_with, why_nothing, why_nothing_with_room, why_placement,
};

#[cfg(test)]
#[path = "dispatch_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "dispatch_urgent_tests.rs"]
mod urgent_tests;
