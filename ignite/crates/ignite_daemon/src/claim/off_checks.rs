//! The refusal of `ignite land` and `ignite close` for a regression ticket that still holds a
//! check the hub has switched off.
//!
//! Upkeep switches off a check that holds the main branch back for an hour with no record of
//! catching a real defect. A switched-off check runs in no gate and no tip round, so a landing
//! that left it broken passed its gate, closed the ticket, and the check's next failure, once
//! someone switched it on, reopened that ticket while another worker was already fixing the
//! same check under a follow-up ticket. A landing or close is therefore refused while the
//! ticket holds such a check, until the worker moves it to the ticket that holds the rest of the
//! work. A justiciar can pass `--allow-off-checks`.
//!
//! A landing's gate runs its ticket's own switched-off checks (see `crate::checks::plan`), and
//! the hub switches each one the gate passed back on when the landing is pushed. Workers once
//! had to switch such a check on themselves before landing, and on 2026-11-28 tip rounds at tips
//! that did not have the fix yet failed it again and held the main branch back for up to an
//! hour. So `ignite land` refuses only for a check its gate did not run and pass, such as one
//! that is not in the tree's listing.
//!
//! A landing by verdict runs its gate on the ticket's own base. Before it pushes the change
//! replayed onto a newer tip, it runs each check it would switch on again on the replayed commit,
//! and only that pass switches the check on (see `crate::land::by_verdict`).
//!
//! A check the ticket holds that fails in the gate and also fails at the landing's base was not
//! broken by the change, so it does not refuse the landing either (see `crate::land::base`).
//! The landing pushes, and the hub releases the ticket instead of closing it, with a comment
//! naming the checks still failing. `ignite close` still refuses, so a ticket never closes with
//! a broken check on it. A regression ticket once held 52 checks from eight landings, and its
//! worker's fix for the first could land only after every other check on it passed.

use std::collections::{BTreeMap, BTreeSet};

use ignite_core::ids::{CheckName, TicketId};
use ignite_core::protocol::client::{Exit, Reply};

use crate::checks::verbs::render;
use crate::checks::{CheckRun, GateRun};
use crate::server::Context;

/// The flag that lets a landing or close go ahead with switched-off checks on its ticket.
pub const ALLOW: &str = "--allow-off-checks";

/// The flag that explicitly retires a deleted regression check held by the landing's ticket once
/// the gate's authoritative listing confirms the check is gone. The hub keeps a switched-off
/// check off until a verified tip containing the landing confirms the deletion with tip
/// verification's own listing, because on 2026-12-12 a gate's listing left out 21 interface
/// checks that the tip's listing still had (see `crate::tip::promotion`).
pub const RETIRE: &str = "--retire-check";

/// The close route rechecks ownership in its write transaction, even if this
/// preliminary lookup fails.
pub fn on_ticket(ctx: &Context, ticket: &TicketId) -> Vec<CheckName> {
    ticket_regressions(ctx, ticket).unwrap_or_default().0
}

/// A failed lookup cannot tell the gate that the ticket has no repairs to prove.
pub fn ticket_regressions(
    ctx: &Context,
    ticket: &TicketId,
) -> ignite_core::traits::Result<(Vec<CheckName>, Vec<CheckName>)> {
    let mut off = Vec::new();
    let mut all = Vec::new();
    for open in ctx.hub.gate_regressions(ticket)? {
        if &open.ticket == ticket && !open.retiring {
            if open.off {
                off.push(open.check.clone());
            }
            all.push(open.check);
        }
    }
    Ok((off, all))
}

/// How a landing settles its ticket's regression checks with the hub.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settled {
    /// Switched-off regressions that the landing's gate ran and passed. A replay has to pass them
    /// again.
    pub switch_on: Vec<CheckName>,
    /// Open regressions explicitly retired after a successful authoritative listing at the
    /// candidate confirmed their deletion.
    pub retire: Vec<CheckName>,
    /// Open regressions held by the ticket that failed in the landing's gate and at its base
    /// too. The hub releases the ticket instead of closing it while any is left.
    pub still_failing: Vec<CheckName>,
}

/// The switched-off checks that a landing's ticket holds, any checks explicitly requested for
/// retirement, and the passes and authoritative listings the landing's gate observed.
#[derive(Debug, Default)]
pub struct Held {
    checks: Vec<CheckName>,
    all_open: BTreeSet<CheckName>,
    requested_retire: Vec<CheckName>,
    passed: BTreeSet<CheckName>,
    failing_at_base: BTreeSet<CheckName>,
    listings: BTreeMap<String, BTreeSet<CheckName>>,
    /// Every family the candidate's manifests declare; empty when no gate pass recorded them.
    declared: BTreeSet<String>,
}

impl Held {
    pub fn new(
        checks: Vec<CheckName>,
        all_open: Vec<CheckName>,
        requested_retire: Vec<CheckName>,
    ) -> Self {
        Self {
            checks,
            all_open: all_open.into_iter().collect(),
            requested_retire,
            passed: BTreeSet::new(),
            failing_at_base: BTreeSet::new(),
            listings: BTreeMap::new(),
            declared: BTreeSet::new(),
        }
    }

    /// The gate merges the exact keys of carried families before this call. A pass
    /// from an earlier candidate alone cannot restore a check after a rebase.
    pub fn note(&mut self, run: &CheckRun) {
        self.failing_at_base.clear();
        self.passed = run
            .passed_keys
            .iter()
            .filter(|key| self.checks.contains(&key.check))
            .map(|key| key.check.clone())
            .collect();
        for (family, listed) in &run.authoritative_listings {
            self.listings.insert(family.clone(), listed.clone());
        }
        if !run.declared_families.is_empty() {
            self.declared.clone_from(&run.declared_families);
        }
        for (family, _) in &run.incomplete_families {
            self.listings.remove(family);
        }
        for failure in &run.listing_build_failures {
            self.listings.remove(&failure.family);
        }
        for family in &run.unlisted {
            self.listings.remove(family);
        }
        for family in &run.cold_families {
            self.listings.remove(family);
        }
    }

    /// Replaces any prior pass's listings and declared families before recording `run`, so a
    /// no-commit revalidation pass at a newer staging tip never reuses stale evidence.
    pub fn note_fresh(&mut self, run: &CheckRun) {
        self.listings.clear();
        self.declared.clear();
        self.note(run);
    }

    /// Switched-off checks held by this ticket that must pass on staging to be restored (those
    /// not explicitly requested for retirement).
    pub fn checks_to_restore(&self) -> Vec<CheckName> {
        self.checks
            .iter()
            .filter(|check| !self.requested_retire.contains(check))
            .cloned()
            .collect()
    }

    /// Families that need an authoritative listing on staging to confirm explicit check
    /// retirements requested for open regressions held by this ticket.
    pub fn retire_families(&self) -> Vec<String> {
        let mut families: Vec<String> = self
            .requested_retire
            .iter()
            .filter(|check| self.all_open.contains(*check))
            .map(|check| check.family().to_owned())
            .collect();
        families.sort();
        families.dedup();
        families
    }

    /// Those of [`Held::retire_families`] that the gate did not list whole, and that the
    /// candidate's manifests still declare.
    pub fn unlisted_retirements(&self) -> Vec<String> {
        let mut families = self.retire_families();
        families.retain(|family| {
            let declared = self.declared.is_empty() || self.declared.contains(family);
            declared && !self.listings.contains_key(family)
        });
        families
    }

    /// Adds the whole listings `run` made to what the gate observed.
    pub fn note_listings(&mut self, run: &CheckRun) {
        self.listings.extend(run.authoritative_listings.clone());
    }

    /// The checks whose open regressions the ticket holds, switched off or not.
    pub fn open(&self) -> &BTreeSet<CheckName> {
        &self.all_open
    }

    /// Notes each held check that `gated`, a gate that passed, left out as known to fail under
    /// `ticket` itself: the landing found it failing at its base as well (see
    /// `crate::land::base`).
    pub fn note_known(&mut self, gated: &GateRun, ticket: &TicketId) {
        for (check, owner) in &gated.known_failing {
            if owner == ticket && self.all_open.contains(check) {
                self.failing_at_base.insert(check.clone());
            }
        }
    }

    /// Exact passes from the gate for the open regressions the landing holds.
    pub fn repair_passes(&self, run: &CheckRun) -> Vec<ignite_core::protocol::hub::ResultKey> {
        run.passed_keys
            .iter()
            .filter(|key| self.all_open.contains(&key.check))
            .cloned()
            .collect()
    }

    pub fn has_regressions(&self) -> bool {
        !self.all_open.is_empty()
    }

    /// Whether the ticket holds any switched-off check or requested any check retirement.
    pub fn any(&self) -> bool {
        !self.checks.is_empty() || !self.requested_retire.is_empty()
    }

    /// Validates any explicit check retirements against authoritative candidate listings and
    /// computes the checks to switch on and retire once the landing is pushed.
    pub fn settle(&self, ticket: &TicketId) -> Result<Settled, Box<Reply>> {
        let mut retire = Vec::new();
        let mut retire_set = BTreeSet::new();
        for check in &self.requested_retire {
            if !self.all_open.contains(check) {
                return Err(Box::new(retire_refusal(
                    format!(
                        "{check} is not an open regression on {ticket}, so this landing cannot \
                         retire it."
                    ),
                    "only an open regression held by this ticket can be retired with --retire-check",
                )));
            }
            let family = check.family();
            // A family the candidate's manifests no longer declare has no listing to run, and
            // none of its checks can run either, so every one of them is deleted.
            let undeclared = !self.declared.is_empty() && !self.declared.contains(family);
            match self.listings.get(family) {
                None if undeclared => {
                    if retire_set.insert(check.clone()) {
                        retire.push(check.clone());
                    }
                }
                None => {
                    return Err(Box::new(retire_refusal(
                        format!(
                            "cannot retire {check}: this landing has no successful authoritative \
                             listing of {family} (its listing was skipped, cold, failed, or \
                             incomplete)."
                        ),
                        "ensure the landing's gate lists that family authoritatively, or retire \
                         it after a verified tip confirms it absent with `ignite ticket \
                         regression retire`",
                    )));
                }
                Some(listed) if listed.contains(check) => {
                    return Err(Box::new(retire_refusal(
                        format!(
                            "cannot retire {check}: it is still present in {family}'s listing."
                        ),
                        "delete the check before retiring it, or let the gate pass it instead",
                    )));
                }
                Some(_) => {
                    if retire_set.insert(check.clone()) {
                        retire.push(check.clone());
                    }
                }
            }
        }
        let mut switch_on = Vec::new();
        let mut unpassed = Vec::new();
        for check in &self.checks {
            if retire_set.contains(check) || self.failing_at_base.contains(check) {
                continue;
            }
            if self.passed.contains(check) {
                switch_on.push(check.clone());
            } else {
                unpassed.push(check.clone());
            }
        }
        let still_failing = self
            .failing_at_base
            .iter()
            .filter(|check| !retire_set.contains(*check))
            .cloned()
            .collect();
        match refusal("land", ticket, &unpassed) {
            Some(refused) => Err(Box::new(refused)),
            None => Ok(Settled {
                switch_on,
                retire,
                still_failing,
            }),
        }
    }
}

fn retire_refusal(reason: String, next: &str) -> Reply {
    let lines = [
        ("refused".to_owned(), reason),
        ("next".to_owned(), next.to_owned()),
    ];
    Reply::text(Exit::CheckFailed, render(&lines))
}

/// The refusal of `verb` (`land` or `close`) on `ticket` while it holds `checks`, which are
/// switched off and which, for `land`, its gate did not run and pass; `None` when it holds none.
pub fn refusal(verb: &str, ticket: &TicketId, checks: &[CheckName]) -> Option<Reply> {
    if checks.is_empty() {
        return None;
    }
    let names: Vec<&str> = checks.iter().map(CheckName::as_str).collect();
    let (why, fixed, deleted) = if verb == "land" {
        (
            "The gate did not run and pass them, so",
            "the gate runs a switched-off check this ticket holds, and the landing switches it \
             on; a check the gate did not run is not in this tree's listing",
            "for a check this change intentionally deleted, pass `--retire-check <check>`",
        )
    } else {
        (
            "They still need a passing gate, so",
            "run `ignite land` to verify the checks, even when the fix already reached staging",
            "for a check intentionally deleted at the verified tip, run `ignite ticket regression \
             retire <check> -m \"<why>\"`",
        )
    };
    let lines = [
        (
            "refused".to_owned(),
            format!(
                "{ticket} holds checks that are switched off and have not passed since they \
                 failed: {}. {why} closing {ticket} now would leave them failing, and their \
                 next failure would reopen it.",
                names.join(", ")
            ),
        ),
        ("fixed".to_owned(), fixed.to_owned()),
        ("deleted".to_owned(), deleted.to_owned()),
        (
            "unfixed".to_owned(),
            "move each check you leave failing to the ticket that holds the rest of its work \
             with `ignite ticket regression move <check> <ticket>`"
                .to_owned(),
        ),
        (
            "next".to_owned(),
            format!("then run ignite {verb} again; a justiciar may pass {ALLOW}"),
        ),
    ];
    Some(Reply::text(Exit::CheckFailed, render(&lines)))
}

/// Takes [`ALLOW`] out of `args`, saying whether it was there.
pub fn take_allow(args: &mut Vec<String>) -> bool {
    let before = args.len();
    args.retain(|arg| arg != ALLOW);
    args.len() != before
}
