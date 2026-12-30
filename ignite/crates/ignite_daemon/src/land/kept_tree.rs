//! The landing tree a landing by verdict keeps between two passes, and when it gives the tree
//! to another landing.
//!
//! The recheck of a landing's turn (see `super::turn`) holds the `staging` lease, so it must
//! build only what changed since the pass before it. The landing therefore keeps the tree of
//! that pass while it waits for the lease. A machine has two or three landing trees, and with a
//! long queue for the lease every one of them was kept by a landing far from its turn. On
//! 2026-12-23 at 6:33 PM Pacific, 19 landings were in that queue and three of them held all three
//! trees of one machine. Landings waited 591 minutes for trees that day, and four of them gave
//! up after 30 minutes with nothing pushed.
//!
//! So a landing that is not next in the queue gives its tree up when a landing on its machine
//! waits for one. It keeps its place in the queue. When it is next, or the lease comes to it
//! sooner, it leaves the queue so that the next landing goes first, and begins an ordinary pass.
//! That pass waits for a tree, the one it had when that is free, and rechecks there without the
//! lease. If the tip has moved by the end of it, the landing keeps the tree and asks for its turn
//! again, ahead of the landings that have lost fewer passes.
//!
//! Between two turns a landing gives its tree up once at most. Two landings can therefore not
//! pass a tree back and forth: the second time, each keeps it until its turn. A landing whose
//! recheck is too long for a turn may give its tree up after each pass. It waits for no turn, and
//! by then it has rechecked and only its push is left.
//!
//! None of these limits hold when a tip round or a release train on the machine has the lease. It
//! may need a tree to finish, and until it does no landing gets the lease. On 2026-12-23 the join
//! of a shipped train held the lease and waited 15 minutes for a tree, while three landings that
//! waited for that lease kept all three. So every landing gives its tree up to such a holder, even
//! the one that is next, and however often it gave one up before. It then stays in the queue until
//! the holder is done: a recheck begun sooner could take the tree back, and the holder is about to
//! move the tip.

use std::sync::Arc;

use ignite_core::ids::{Commit, MachineId};
use ignite_core::protocol::tickets::LeaseBusy;

use super::env::{GateTree, LandTrees};

/// A landing tree kept leased between two passes. It is freed when this is dropped.
///
/// A cloud container's checkout is kept so after every pass (see [`LandTrees::lends_only_tree`]),
/// also one whose checks failed. On any machine the tree of a turn that its limit cut off is kept,
/// so that the next pass continues the build. On 2026-12-30 a cloud landing lost its checkout that
/// way and compiled 58 units, 929 CPU-seconds, for the commit it had just spent its turn building.
pub(crate) struct KeptTree {
    trees: Arc<dyn LandTrees>,
    tree: Option<GateTree>,
    built: Commit,
}

impl KeptTree {
    pub(crate) fn new(trees: Arc<dyn LandTrees>, tree: GateTree, built: Commit) -> KeptTree {
        KeptTree {
            trees,
            tree: Some(tree),
            built,
        }
    }

    /// Gives up the guard because the landing leased `tree` again. A tree other than the kept
    /// one frees the kept one.
    pub(crate) fn leased_again(mut self, tree: &GateTree) {
        if self.tree.as_ref() == Some(tree) {
            self.tree = None;
        }
    }
}

impl Drop for KeptTree {
    fn drop(&mut self) {
        if let Some(tree) = self.tree.take()
            && let Err(error) = self.trees.release_landing(&tree.tree, Some(&self.built))
        {
            eprintln!("ignite: landing tree {} not freed: {error}", tree.tree);
        }
    }
}

/// Whether a tip round or a release train on `machine` has the lease that `busy` is about.
pub(super) fn round_holds(busy: &LeaseBusy, machine: &MachineId) -> bool {
    let said = &busy.payload;
    matches!(said["class"].as_str(), Some("tip" | "train"))
        && said["machine"].as_str() == Some(machine.as_str())
}

/// Whether a landing has given its tree to another one since its last turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Gave {
    /// It has not, so it may.
    #[default]
    No,
    /// It has, and it has begun no pass since: it may not take a turn.
    Waits,
    /// It has, and it keeps the tree of any later pass until its turn, or until a round needs it
    /// (see [`round_holds`]).
    Once,
}

/// The tree a landing keeps for its next pass, if any.
#[derive(Default)]
pub(super) struct Kept {
    tree: Option<KeptTree>,
    gave: Gave,
    /// Whether the last tree it kept went to another landing during a wait for a protected one.
    freed: bool,
}

impl Kept {
    pub(super) fn set(&mut self, tree: KeptTree) {
        self.tree = Some(tree);
        self.freed = false;
    }

    pub(super) fn take(&mut self) -> Option<KeptTree> {
        self.tree.take()
    }

    /// Frees the tree.
    pub(super) fn free(&mut self) {
        self.tree = None;
    }

    /// Frees the tree if another landing on the machine waits for one.
    pub(super) fn free_if_wanted(&mut self) {
        if (self.tree.as_ref()).is_some_and(|kept| kept.trees.replay_waits()) {
            self.tree = None;
            self.freed = true;
        }
    }

    /// Whether [`Kept::free_if_wanted`] freed the tree and the landing has kept none since.
    pub(super) fn was_freed(&self) -> bool {
        self.freed
    }

    pub(super) fn is_some(&self) -> bool {
        self.tree.is_some()
    }

    /// Gives the tree up while the landing waits for the lease that `busy` says another one has:
    /// only when a tree on `machine` is waited for, and either this landing is not next in the
    /// queue and gave none up since its last turn, or a round on `machine` has the lease.
    pub(super) fn give_way(&mut self, busy: &LeaseBusy, machine: &MachineId) {
        let far = busy.position.is_some_and(|position| position > 1);
        if (far && self.gave == Gave::No || round_holds(busy, machine))
            && self
                .tree
                .as_ref()
                .is_some_and(|kept| kept.trees.replay_waits())
        {
            self.tree = None;
            self.gave = Gave::Waits;
        }
    }

    /// Whether the landing gave its tree up and has to recheck in one before its turn.
    pub(super) fn gave_up(&self) -> bool {
        self.gave == Gave::Waits
    }

    /// Begins the pass that rechecks without the lease, if the landing gave its tree up.
    pub(super) fn begins_recheck(&mut self) -> bool {
        let gave_up = self.gave_up();
        if gave_up {
            self.gave = Gave::Once;
        }
        gave_up
    }

    /// Notes that the landing has its turn, or begins a pass that cannot be one, after which it
    /// may give a tree up again.
    pub(super) fn may_give_again(&mut self) {
        self.gave = Gave::No;
    }
}
