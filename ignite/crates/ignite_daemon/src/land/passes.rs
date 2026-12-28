//! What a landing keeps from one pass to the next (see "Landing" in `docs/ignite.md`).
//!
//! A landing whose tip moved while its gate ran rebases onto the new tip and gates again. On
//! 2026-11-18 each such pass re-ran the whole gate, often in another landing tree that had to
//! build again from where that tree last stood, and under load a pass took 10 minutes or more,
//! during which the tip moved again. Two things now make a lost race cheap:
//!
//! - [`GateHome`]: a landing gates every pass in the tree it gated its first pass in. A landing
//!   tree stays leased to the landing until it ends and is checked out at each new rebased
//!   commit, so its builds are incremental from the last pass; a landing that started in its
//!   ticket tree stays there, because the rebase moves that tree too. A landing whose branch
//!   was rebased over other commits starts in its ticket tree too when that tree leaves less to
//!   build than any free landing tree (see [`LandTrees::ticket_builds_less`]). So does one
//!   whose ticket tree's recorded build (see [`LandTrees::ticket_built`]) is not the rebased
//!   commit, such as a retry after a land that failed in a landing tree: that landing tree
//!   built the rebased commit, and is freed with that commit recorded so the retry finds it.
//! - [`Passed`]: the last gate that passed, so the next pass judges again only the families
//!   whose inputs the commits landed since touch (see [`Carried`]). In verdict mode, where only
//!   a change to Ignite's own source is gated on the exact tip, the next pass judges again only
//!   the families that guarantee is for (see [`Landing::exact_tip_families`]).

use std::sync::Arc;

use ignite_core::config::LandMode;
use ignite_core::ids::Commit;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::traits::Result;

use super::env::{GateTree, LandTrees, TicketTree};
use super::set_aside::Settled;
use super::{Landing, Rebased};
use crate::checks::{Carried, GateRun};
use crate::server::Context;
use crate::steps;

/// Where a landing gates its passes.
enum Place {
    /// The ticket tree, which every rebase moves to the new rebased commit.
    Ticket,
    /// A landing tree leased to this landing until it ends, and the commit it was last checked
    /// out at for a gate, which its builds match once that gate ran.
    Landing(GateTree, Commit),
}

/// The tree a landing gates in, chosen on its first gated pass and kept for the rest. A
/// landing tree it holds is freed when this is dropped, however the landing ends.
pub(super) struct GateHome {
    trees: Arc<dyn LandTrees>,
    place: Option<Place>,
    /// The commit the ticket tree's builds match: its recorded build when there is one, else
    /// the commit it had checked out before the landing's first rebase; `None` when neither
    /// could be read.
    built: Option<Commit>,
    /// Whether `built` is the ticket tree's recorded build rather than its checked-out commit.
    recorded: bool,
}

impl GateHome {
    /// The home of a landing of `ticket`, before its first rebase.
    pub(super) fn new(trees: Arc<dyn LandTrees>, ticket: &TicketTree) -> Self {
        let recorded = trees.ticket_built(&ticket.tree).ok().flatten();
        let checked_out = trees.head(&ticket.path).ok();
        Self {
            trees,
            place: None,
            recorded: recorded.is_some(),
            built: recorded.or(checked_out),
        }
    }

    /// Whether the ticket tree has built the rebased commit when nothing landed since the
    /// branch's base. Its recorded build must be `onto` or `head`; when there is no record, it
    /// is taken to have built it, as before builds were recorded. An earlier `ignite land` that
    /// failed in a landing tree, `ignite sync` or a rebase resolved by hand moves the tree's
    /// source without building there, and a gate in it then rebuilt everything the rebase
    /// changed.
    fn ticket_built_rebased(&self, rebased: &Rebased) -> bool {
        !self.recorded
            || self
                .built
                .as_ref()
                .is_some_and(|built| *built == rebased.onto || *built == rebased.head)
    }

    /// The tree this pass gates the rebased commit `head`, which changes `change` from the tip,
    /// in. The first pass gates in the ticket tree when nothing landed since the branch's base
    /// and the ticket tree has built that commit already (see [`Self::ticket_built_rebased`]),
    /// or when it leaves less to build than any free landing tree; otherwise in the free
    /// landing tree built nearest it, or in the ticket tree when every landing tree is busy.
    /// Later passes keep that tree; a landing tree is checked out at `head`.
    pub(super) fn for_pass(
        &mut self,
        holder: &str,
        rebased: &Rebased,
        ticket_tree: &TicketTree,
        change: &[String],
    ) -> Result<GateTree> {
        let Rebased {
            head, landed_since, ..
        } = rebased;
        let ticket = GateTree {
            tree: ticket_tree.tree.clone(),
            path: ticket_tree.path.clone(),
        };
        match self.place.take() {
            Some(Place::Ticket) => {
                self.place = Some(Place::Ticket);
                return Ok(ticket);
            }
            None if (*landed_since == 0 && self.ticket_built_rebased(rebased))
                || self.ticket_builds_less(ticket_tree, head, change) =>
            {
                self.place = Some(Place::Ticket);
                return Ok(ticket);
            }
            Some(Place::Landing(kept, gated)) => {
                steps::step(format!("moving {} to the rebased commit", kept.tree));
                let leased = self.trees.lease_landing(holder, head);
                // A tree other than the one held (a lease with no handle to match it by) means
                // the held one is no longer this landing's to keep.
                if !matches!(&leased, Ok(Some(tree)) if tree.tree == kept.tree) {
                    self.free(&kept, Some(&gated));
                }
                self.place = Some(Self::place(leased?, head));
            }
            None => {
                steps::step("taking a landing tree");
                self.place = Some(Self::place(self.trees.lease_landing(holder, head)?, head));
            }
        }
        Ok(match &self.place {
            Some(Place::Landing(tree, _)) => tree.clone(),
            _ => ticket,
        })
    }

    /// Where a pass gates given the landing tree leased for it at `head`, if any. The gate runs
    /// right after the lease, so the tree's builds match `head` from then on.
    fn place(leased: Option<GateTree>, head: &Commit) -> Place {
        match leased {
            Some(tree) => Place::Landing(tree, head.clone()),
            None => Place::Ticket,
        }
    }

    /// Whether the ticket tree leaves less to build at `head` than any free landing tree. A
    /// failure to measure keeps the landing tree, as before there was a measure.
    fn ticket_builds_less(&self, ticket: &TicketTree, head: &Commit, change: &[String]) -> bool {
        match self
            .trees
            .ticket_builds_less(&ticket.tree, self.built.as_ref(), head, change)
        {
            Ok(less) => {
                if less {
                    steps::step(format!(
                        "gating in {}, which leaves less to build than any free landing tree",
                        ticket.tree
                    ));
                }
                less
            }
            Err(error) => {
                eprintln!("ignite: the landing trees' builds were not measured: {error}");
                false
            }
        }
    }

    /// Frees the landing tree the landing holds, if any, recording that its builds match
    /// `built`, or else the commit its last gate ran at. A landing that fails keeps its ticket
    /// tree at the rebased commit without building there, so its retry looks for the landing
    /// tree that built that commit (see [`Trees::lease_landing`] and
    /// [`Trees::ticket_builds_less`]). A build cut short by `ignite stop` leaves Cargo's
    /// incremental state valid, and the record only measures nearness, so it is recorded too.
    ///
    /// [`Trees::lease_landing`]: crate::trees::Trees::lease_landing
    /// [`Trees::ticket_builds_less`]: crate::trees::Trees::ticket_builds_less
    pub(super) fn release(&mut self, built: Option<&Commit>) {
        if let Some(Place::Landing(tree, gated)) = self.place.take() {
            self.free(&tree, Some(built.unwrap_or(&gated)));
        }
    }

    /// Frees the landing tree the landing holds, if any, while it waits for something else. One
    /// that gates in its ticket tree stays there.
    pub(super) fn give_back(&mut self) {
        if matches!(self.place, Some(Place::Landing(..))) {
            self.release(None);
        }
    }

    fn free(&self, tree: &GateTree, built: Option<&Commit>) {
        if let Err(error) = self.trees.release_landing(&tree.tree, built) {
            eprintln!("ignite: landing tree {} not freed: {error}", tree.tree);
        }
    }
}

impl Drop for GateHome {
    fn drop(&mut self) {
        self.release(None);
    }
}

/// The last gate of a landing that passed, and what it gated.
pub(crate) struct Passed {
    /// The rebased commit the gate passed on.
    head: Commit,
    /// The change's own files on that commit.
    changed: Vec<String>,
    pub(crate) gated: GateRun,
    /// Whether every family of the gate passed, not only those that `gated` keeps.
    whole: bool,
}

impl Passed {
    pub(crate) fn new(head: Commit, changed: Vec<String>, gated: GateRun) -> Self {
        Self {
            head,
            changed,
            gated,
            whole: true,
        }
    }

    /// What is left of a gate that did not pass: `gated` holds only the families that did, so
    /// the next gate judges the others again.
    pub(super) fn partial(head: Commit, changed: Vec<String>, gated: GateRun) -> Self {
        Self {
            whole: false,
            ..Self::new(head, changed, gated)
        }
    }

    /// What the gate of `head` may carry over from this one, judging again only the families in
    /// `rejudged` when it is set (see [`Carried::rejudged`]). `None` when the change's own files
    /// differ from those this gate passed with (a rebase that merged a landed edit into one of
    /// them), because the gate decides which families the change can affect from them.
    pub(crate) fn carried(
        &self,
        ctx: &Context,
        head: &Commit,
        changed: &[String],
        rejudged: Option<Vec<String>>,
    ) -> Result<Option<Carried>> {
        if self.changed != changed {
            return Ok(None);
        }
        Ok(Some(Carried {
            families: self.gated.scoped.clone(),
            moved: ctx.git.changed(&self.head, head)?,
            rejudged,
            repatched: None,
        }))
    }

    /// A failed gate supplies no verdict on its base. Reuse its completed families only
    /// when neither their inputs nor the part of the patch they judge changed.
    pub(super) fn unchanged(&self, changed_inputs: Vec<String>) -> Carried {
        Carried {
            families: self.gated.scoped.clone(),
            repatched: Some(changed_inputs),
            ..Carried::default()
        }
    }

    /// Adds what a later pass found out about the checks of `keys`, which this gate left out (see
    /// `super::set_aside`). The next gate judges the family of one in `settled.again` again.
    pub(super) fn settle(&mut self, keys: &[ResultKey], settled: &Settled) {
        let gated = &mut self.gated;
        let known = &mut gated.known_failing;
        known.retain(|(check, _)| !keys.iter().any(|key| key.check == *check));
        known.extend(settled.known.iter().map(|(c, t)| (c.clone(), t.clone())));
        gated.run.outcomes.extend(settled.passed.iter().cloned());
        for check in &settled.again {
            gated.scoped.retain(|family| family != check.family());
            self.whole = false;
        }
    }

    /// Whether the whole gate passed, so that a gate after it judges again only the families
    /// that the commits landed since can send back.
    pub(super) fn whole(&self) -> bool {
        self.whole
    }

    /// `gated`, which carried families over from this gate, with this gate's verdicts on those
    /// families added as answered from the cache, so the landing's output and the release
    /// branch's decision see every family the change can affect. A carried family whose checks
    /// this gate left to tip verification is left there again, as are its displaced catches
    /// (the witness checks of recent fixes the gate's limits kept out) and, for a build family,
    /// its deferred build.
    pub(crate) fn merge(&self, mut gated: GateRun) -> GateRun {
        let carried: Vec<_> = self
            .gated
            .run
            .outcomes
            .iter()
            .filter(|(check, _)| gated.carried.iter().any(|f| f == check.family()))
            .cloned()
            .collect();
        gated.run.from_cache += u32::try_from(carried.len()).unwrap_or(u32::MAX);
        gated.run.outcomes.extend(carried);
        gated.run.passed_keys.extend(
            self.gated
                .run
                .passed_keys
                .iter()
                .filter(|key| gated.carried.iter().any(|f| f == key.check.family()))
                .cloned(),
        );
        gated.left = gated.left.max(self.gated.left);
        for known in &self.gated.known_failing {
            let carried = gated.carried.iter().any(|f| f == known.0.family());
            if carried && !gated.known_failing.contains(known) {
                gated.known_failing.push(known.clone());
            }
        }
        for check in &self.gated.displaced_catches {
            let carried = gated.carried.iter().any(|f| f == check.family());
            if carried && !gated.displaced_catches.contains(check) {
                gated.displaced_catches.push(check.clone());
            }
        }
        for family in &gated.carried {
            if self.gated.deferred_builds.contains(family)
                && !gated.deferred_builds.contains(family)
            {
                gated.deferred_builds.push(family.clone());
            }
            if let Some(left) = self.gated.left_by_family.get(family) {
                gated.left_by_family.insert(family.clone(), *left);
            }
            if self.gated.run.cold_families.contains(family) {
                gated.run.cold_families.push(family.clone());
            }
        }
        gated
    }
}

impl Landing {
    /// The families a pass of a change to Ignite's own source judges again after the tip moved,
    /// in verdict mode: the release family and the `[express] families`, which compile and test
    /// Ignite, and the `builds = true` families when `[land] recheck_builds` is set, as a replay
    /// by verdict runs them again. `None` in strict mode, where every family is checked on the
    /// exact tip.
    ///
    /// Verdict mode gates such a change on the exact tip only so that the commit that moves the
    /// release ref, which every daemon builds and restarts into, was compiled and tested as it
    /// lands ("Changes to Ignite's own source" in `docs/ignite.md`). Any other family answers
    /// what a verdict answers for any other change, so the commits landed since, each of which
    /// passed its own gate, do not send it back to be judged; tip verification checks the
    /// combination as it does after every verdict.
    pub(super) fn exact_tip_families(&self, ctx: &Context) -> Option<Vec<String>> {
        if ctx.config.land.mode != LandMode::Verdict {
            return None;
        }
        let mut families: Vec<String> = ctx
            .config
            .repository
            .release_family
            .clone()
            .into_iter()
            .collect();
        if let Some(express) = &ctx.config.express {
            families.extend(express.families.iter().cloned());
        }
        if ctx.config.land.recheck_builds {
            families.extend(self.gate.build_families().into_keys());
        }
        families.sort();
        families.dedup();
        Some(families)
    }
}
