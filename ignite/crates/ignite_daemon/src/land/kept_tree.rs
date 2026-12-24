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

use std::sync::Arc;

use ignite_core::ids::Commit;
use ignite_core::protocol::tickets::LeaseBusy;

use super::env::{GateTree, LandTrees};

/// A landing tree kept leased between two passes. It is freed when this is dropped.
///
/// A cloud container's checkout is kept so after every pass (see [`LandTrees::lends_only_tree`]).
pub(super) struct KeptTree {
    trees: Arc<dyn LandTrees>,
    tree: Option<GateTree>,
    built: Commit,
}

impl KeptTree {
    pub(super) fn new(trees: Arc<dyn LandTrees>, tree: GateTree, built: Commit) -> KeptTree {
        KeptTree {
            trees,
            tree: Some(tree),
            built,
        }
    }

    /// Gives up the guard because the landing leased `tree` again. A tree other than the kept
    /// one frees the kept one.
    pub(super) fn leased_again(mut self, tree: &GateTree) {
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

/// Whether a landing has given its tree to another one since its last turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Gave {
    /// It has not, so it may.
    #[default]
    No,
    /// It has, and it has begun no pass since: it may not take a turn.
    Waits,
    /// It has, and it keeps the tree of any later pass until its turn.
    Once,
}

/// The tree a landing keeps for its next pass, if any.
#[derive(Default)]
pub(super) struct Kept {
    tree: Option<KeptTree>,
    gave: Gave,
}

impl Kept {
    pub(super) fn set(&mut self, tree: KeptTree) {
        self.tree = Some(tree);
    }

    pub(super) fn take(&mut self) -> Option<KeptTree> {
        self.tree.take()
    }

    /// Frees the tree.
    pub(super) fn free(&mut self) {
        self.tree = None;
    }

    pub(super) fn is_some(&self) -> bool {
        self.tree.is_some()
    }

    /// Gives the tree up while the landing waits for the lease that `busy` says another one has:
    /// only when it is not next in the queue and another landing on the machine waits for a tree.
    pub(super) fn give_way(&mut self, busy: &LeaseBusy) {
        let far = busy.position.is_some_and(|position| position > 1);
        if far
            && self.gave == Gave::No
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
