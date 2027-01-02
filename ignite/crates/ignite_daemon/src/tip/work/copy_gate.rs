//! The gates of one change's copy for the integration branch, each of which starts from the one
//! before.
//!
//! Landings move the integration branch while a release train's repair is gated for it, so the
//! copy is gated again, the last time while it holds the branch's lease and every landing waits.
//! On December 24 that last gate ran everything again and built for 15 minutes for train 35. It
//! now works as a landing's later pass does: a family that the earlier gate passed, and none of
//! whose inputs the commits landed since touch, is carried over, and the gate runs in the tree
//! that the earlier one built in.

use ignite_core::ids::{CheckName, Commit};
use ignite_core::traits::Result;

use super::{CheckTipWork, LastTree, RESERVE_WAIT_S, options};
use crate::checks::{Carried, Excused, GateRun};
use crate::land::kept_tree::KeptTree;
use crate::land::passes::Passed;
use crate::server::Context;
use ignite_core::protocol::hub::RunStage;

/// What the gates of one copy leave for the next. Its landing tree is freed when this is dropped.
pub struct CopyGates {
    /// Who leases the tree. It stays the same from gate to gate, because a lease is given back to
    /// the same holder.
    holder: String,
    passed: Option<Passed>,
    tree: Option<KeptTree>,
}

impl CopyGates {
    /// Before the first gate of the copy of `source`.
    pub fn new(source: &Commit) -> Self {
        Self {
            holder: format!("tip copy of {source}"),
            passed: None,
            tree: None,
        }
    }

    /// What the gate of `head`, which changes the files `changed`, may carry over from the last
    /// gate that passed. `None` when there is none, or it passed with other files changed.
    pub(in crate::tip) fn carried(
        &self,
        ctx: &Context,
        head: &Commit,
        changed: &[String],
    ) -> Result<Option<Carried>> {
        match &self.passed {
            Some(earlier) => earlier.carried(ctx, head, changed, None),
            None => Ok(None),
        }
    }

    /// Notes that the gate of `head` passed.
    pub(in crate::tip) fn note_passed(
        &mut self,
        head: &Commit,
        changed: &[String],
        gated: GateRun,
    ) {
        self.passed = Some(Passed::new(head.clone(), changed.to_vec(), gated));
    }
}

impl CheckTipWork {
    /// See [`crate::tip::TipWork::copy_gate`].
    pub(super) fn gate_copy(
        &self,
        ctx: &Context,
        commit: &Commit,
        changed: &[String],
        earlier: &mut CopyGates,
    ) -> Result<Option<Vec<CheckName>>> {
        let mut options = options(false, true);
        options.stage = RunStage::Gate;
        let carried = earlier.carried(ctx, commit, changed)?;
        // Prefer a tree that already holds the products this repair's gate will build. Passing no
        // products left a retry round picking a closer tree whose profiles had been cleaned,
        // throwing away the warm builds from the previous round.
        let products = match &carried {
            Some(carried) => {
                self.products_for(|name| carried.families.iter().any(|family| family == name))
            }
            None => self.checks.gate_products_for_paths(ctx, changed),
        };
        // Landings wait for this gate, so it may take the last free tree at once.
        let tree = self.wait_for_lease_after(
            ctx,
            &earlier.holder,
            commit,
            &products,
            LastTree::Waited(RESERVE_WAIT_S),
        )?;
        if let Some(kept) = earlier.tree.take() {
            kept.leased_again(&tree);
        }
        let gated =
            self.checks
                .gate_carrying(ctx, &tree.tree, &options, carried.as_ref(), &Excused::new());
        earlier.tree = Some(KeptTree::new(self.trees.clone(), tree, commit.clone()));
        if !gated.run.passed() {
            return Ok(None);
        }
        let gated = match &earlier.passed {
            Some(last) if carried.is_some() => last.merge(gated),
            _ => gated,
        };
        let displaced = gated.displaced_catches.clone();
        earlier.note_passed(commit, changed, gated);
        Ok(Some(displaced))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::round_work;
    use super::*;
    use crate::checks::tip_test_world;
    use crate::land::env::LandTrees as _;
    use crate::tip::TipWork as _;

    const MANIFEST: &str = r#"
[family.unit]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
list = "lister"
run = "runner {checks}"
inputs = ["src"]
"#;

    #[test]
    fn a_copys_next_gate_runs_what_moved_and_stays_in_the_same_tree() {
        let changed = ["src/a".to_owned()];
        let listing = "{\"check\": \"unit:a\"}\n";
        let (ctx, checks, git, ..) = tip_test_world(MANIFEST, &["src/a"], listing);
        let (_, work, trees, _) = round_work();
        let work = CheckTipWork { checks, ..work };
        let [first, second, third] =
            ["a1b2c3d", "b2c3d4e", "c3d4e5f"].map(|c| Commit::new(c).unwrap());
        git.set_changed(&first, &second, &["docs/unread"]);
        git.set_changed(&second, &third, &["src/b"]);
        let mut gates = CopyGates::new(&first);
        let mut carried_by = |commit: &Commit| {
            work.copy_gate(&ctx, commit, &changed, &mut gates)
                .unwrap()
                .expect("the gate passed");
            let last = gates.passed.as_ref().unwrap();
            assert_eq!(last.gated.scoped, ["unit"]);
            last.gated.carried.clone()
        };

        assert!(carried_by(&first).is_empty());
        // A landing that takes a tree in between never gets the copy's.
        trees.lease_landing("land", &first).unwrap().unwrap();
        assert_eq!(carried_by(&second), ["unit"]);
        assert!(carried_by(&third).is_empty(), "src/b is an input of unit");
        assert_eq!(trees.leased.lock().unwrap().len(), 2);

        // A copy that changes other files than the one that passed is gated whole.
        let other = ["src/b".to_owned()];
        assert_eq!(gates.carried(&ctx, &third, &other).unwrap(), None);
        assert!(trees.freed.lock().unwrap().is_empty());
        drop(gates);
        let freed = trees.freed.lock().unwrap();
        assert_eq!(freed.len(), 1);
        assert_eq!(freed[0].1, Some(third));
    }

    #[test]
    fn a_copys_first_gate_prefers_trees_holding_its_changed_families_products() {
        let manifest = r#"
[product.client-bin]
build = "make client-bin"
inputs = ["client"]
outputs = ["out-client"]

[product.engine-bin]
build = "make engine-bin"
inputs = ["engine"]
outputs = ["out-engine"]

[family.client-unit]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
needs = ["client-bin"]
list = "lister"
run = "runner {checks}"
inputs = ["client"]

[family.engine-unit]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
needs = ["engine-bin"]
list = "lister"
run = "runner {checks}"
inputs = ["engine"]
"#;
        let changed = ["client/src/lib.rs".to_owned()];
        let listing = "{\"check\": \"client-unit:a\"}\n";
        let (ctx, checks, git, ..) = tip_test_world(manifest, &["client/src/lib.rs"], listing);
        let base = Commit::new("0000000").unwrap();
        let commit = Commit::new("a1b2c3d").unwrap();
        git.set_tip("staging", base.clone());
        git.set_changed(&base, &commit, &["client/src/lib.rs"]);
        git.set_object(
            "client/src/lib.rs",
            ignite_core::ids::Oid::new("a".repeat(40)).unwrap(),
        );
        let (_, work, trees, _) = round_work();
        let work = CheckTipWork { checks, ..work };
        let mut gates = CopyGates::new(&commit);

        let _ = work.copy_gate(&ctx, &commit, &changed, &mut gates).unwrap();

        let requested = trees.products.lock().unwrap().clone();
        assert_eq!(requested, vec![vec!["client-bin".to_owned()]]);
    }
}
