//! The cores of a landing whose lint checks run beside its listing.
//!
//! A landing's gate used to list its families, with the builds that needs, before it ran its lint
//! checks, so it asked for one build at a time. Now both go on at once (`checks/early.rs`), and a
//! landing must not take cores from other work by that. While a lint check of a landing holds a
//! grant or waits for one:
//!
//! - The landing's lint and listing commands together hold at most what one command may hold of
//!   the shared cores. Idle reserve cores lent to them ([`Ledger::agent_loan_room`]) come on top,
//!   because they take no shared core from other work and a tip build takes them back at once.
//!   They used to count too, so on a machine where one command may hold three cores, a landing's
//!   Clippy kept its own listing waiting beside three idle reserve cores. In the six hours to
//!   12:39 PM Pacific on December 29, 2026, landings on the two machines that waited longest spent
//!   34 minutes waiting for their own other part, by this rule or the next one.
//! - The lint goes first. No listing command starts or grows while a lint check waits or is short
//!   of its cores, and each listing build gives one core back on each step until it has one left.
//! - The landing starts at most one command and grows at most one in a step, so each decision
//!   counts the cores of the one before it.
//!
//! Once no lint check is left, the listing is scheduled as any other work. A daemon that restarts
//! does not know which part an adopted command belongs to, so it leaves that command out until it
//! ends.

use std::collections::BTreeSet;

use ignite_core::ids::TreeId;

use super::{Beside, GrantRequest, Held, Ledger, Waiter, gives_back};

fn lint_of(beside: Option<&Beside>, tree: &TreeId) -> bool {
    beside.is_some_and(|b| b.lint && b.tree == *tree)
}

impl Ledger {
    /// The cores held by both parts of the landing in `tree`, less those lent from idle reserves.
    fn held_beside(&self, tree: &TreeId) -> u32 {
        self.held
            .values()
            .filter(|h| h.beside.as_ref().is_some_and(|b| b.tree == *tree))
            .map(|h| h.cores.saturating_sub(h.agent_lent))
            .sum()
    }

    fn lint_waits(&self, tree: &TreeId) -> bool {
        self.waiting
            .iter()
            .any(|w| lint_of(w.request.beside.as_ref(), tree))
    }

    fn lint_runs(&self, tree: &TreeId) -> bool {
        self.held.values().any(|h| lint_of(h.beside.as_ref(), tree))
    }

    /// The cores that waiting lint checks would take. A build that takes the cores nothing else
    /// wants ([`Ledger::resize_alone`]) leaves these free: it used to take back the core that
    /// [`Ledger::give_to_lints`] had just taken from it, so in a cloud container a lint check of
    /// under a second waited until the build ended.
    pub(super) fn wanted_by_lints(&self) -> u32 {
        self.waiting
            .iter()
            .filter(|w| w.request.beside.as_ref().is_some_and(|b| b.lint))
            .map(|w| self.want_of(w))
            .sum()
    }

    /// Whether a lint check of the landing in `tree` waits or holds fewer cores than it could use.
    fn lint_short(&self, tree: &TreeId) -> bool {
        self.lint_waits(tree)
            || self.held.values().any(|h| {
                lint_of(h.beside.as_ref(), tree)
                    && !h.stopping
                    && !h.usage.idle(h.cores)
                    && h.grows_to.is_some_and(|to| h.cores < to)
            })
    }

    /// The shared cores left to the landing of `request` while its lint checks run beside its
    /// listing; `None` for any other request.
    pub(super) fn room_beside(&self, request: &GrantRequest) -> Option<u32> {
        let tree = &request.beside.as_ref()?.tree;
        (self.lint_waits(tree) || self.lint_runs(tree)).then(|| {
            let most = self.limits.max_for(request).max(self.limits.max_alone());
            most.saturating_sub(self.held_beside(tree))
        })
    }

    /// Whether `waiter` starts nothing in this step for its own landing's sake. `starting` holds
    /// the landings that already start a command in it, and `loan_room` is the idle reserve cores
    /// it may borrow, on which it can start when its landing holds all it may of the shared ones.
    pub(super) fn waits_for_own(
        &self,
        waiter: &Waiter,
        starting: &BTreeSet<TreeId>,
        loan_room: u32,
    ) -> bool {
        let Some(beside) = &waiter.request.beside else {
            return false;
        };
        self.room_beside(&waiter.request).is_some_and(|room| {
            room + loan_room == 0
                || starting.contains(&beside.tree)
                || !beside.lint && self.lint_waits(&beside.tree)
        })
    }

    /// The cores `held` lacks and may grow by. A command that leaves most of its cores idle
    /// ([`GrantUse::idle`](super::GrantUse::idle)) lacks none. On December 25, 2026, commands
    /// that used 0.04 to 0.13 cores held grants for over half an hour while landings waited up
    /// to 58 minutes for cores. Such a command lends its idle cores. While it still counted as
    /// short of what it had asked for, it could grow into them again, and a landing's build
    /// that did so also kept every lower class from starting.
    pub(super) fn missing(&self, held: &Held) -> u32 {
        if held.usage.idle(held.cores) {
            return 0;
        }
        let missing = held
            .grows_to
            .map_or(0, |most| most.saturating_sub(held.cores));
        let Some(beside) = held.beside.as_ref().filter(|_| missing > 0) else {
            return missing;
        };
        let tree = &beside.tree;
        if beside.lint {
            // An urgent landing's command may hold more than another's.
            let most = held.grows_to.unwrap_or(0).max(self.limits.max_alone());
            missing.min(most.saturating_sub(self.held_beside(tree)))
        } else if !self.lint_waits(tree) && !self.lint_runs(tree) {
            missing
        } else if self.lint_short(tree) {
            0
        } else {
            let most = held.grows_to.unwrap_or(0).max(self.limits.max_alone());
            missing.min(most.saturating_sub(self.held_beside(tree)))
        }
    }

    /// `short`, growing grants with the cores each lacks, with one grant kept of each landing
    /// whose lint checks run: a lint check before a listing.
    pub(super) fn one_of_each_landing(&self, short: Vec<(u64, u32)>) -> Vec<(u64, u32)> {
        let of = |id: u64| self.held[&id].beside.as_ref();
        let mut grows = BTreeSet::new();
        let mut kept: BTreeSet<u64> = BTreeSet::new();
        for lint in [true, false] {
            for &(id, _) in &short {
                let first = of(id).is_none_or(|b| {
                    b.lint == lint && (!self.lint_runs(&b.tree) || grows.insert(&b.tree))
                });
                if first {
                    kept.insert(id);
                }
            }
        }
        short
            .into_iter()
            .filter(|(id, _)| kept.contains(id))
            .collect()
    }

    /// Takes one core from each listing build of a landing whose lint check waits or is short,
    /// and adds it to `resized`. A grant this step already changed keeps its size.
    pub(super) fn give_to_lints(&mut self, resized: &mut Vec<(u64, u32)>) {
        let giving: Vec<u64> = self
            .held
            .iter()
            .filter(|(id, h)| {
                h.beside
                    .as_ref()
                    .is_some_and(|b| !b.lint && self.lint_short(&b.tree))
                    && !h.stopping
                    && h.cores > 1
                    && gives_back(h) > 0
                    && !resized.iter().any(|(done, _)| done == *id)
            })
            .map(|(&id, _)| id)
            .collect();
        for id in giving {
            let held = self.held.get_mut(&id).expect("a giving grant is held");
            held.cores -= 1;
            held.agent_lent = held.agent_lent.min(held.cores);
            resized.push((id, held.cores));
        }
    }
}
