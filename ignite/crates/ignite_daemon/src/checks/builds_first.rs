//! Orders a tip round's builds: the builds that many checks wait for before the others, and
//! every build before a listing that reads the directories it writes.
//!
//! A listing holds the products it reads for as long as it runs, and a build that replaces them
//! waits for it to end. In the first round of release train 37 (December 24, 2026)
//! the listing of `client-interface` read `client/target/debug` for 230 seconds. The builds of
//! `client` and `client-tests`, asked for 12 minutes earlier and 37 and 79 seconds long, waited
//! for it, and then for the next listing.
//!
//! The families of a round ask for their builds at once, on threads of one process. So when a
//! listing's own products are ready, it first waits for the builds the round's other families
//! have asked for of the same directories. It holds nothing meanwhile, so no build waits for it,
//! and then it runs beside the other listings. A landing's listings do not wait.
//!
//! The listings also ask for their builds at once, so whichever thread came first took a shared
//! build directory. In the first rounds of release trains 66, 68 and 69 (December 29 and 30,
//! 2026) that was the nine-minute build of the engine's programs, and the client's and the Rust
//! tests' builds, which far more checks wait for, queued behind it. So a product may name a
//! later [`round_turn`](ignite_core::manifest::Product::round_turn), and a tip round's listings
//! say which families are going to build before any of them asks.

use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ignite_core::ids::TreeId;

use super::products::Access;
use super::{Checks, OpenTree};
use crate::build::outputs_overlap;
use crate::server::Context;
use crate::steps::waited::{BuildWait, waiting_with_progress};

/// How often a waiting listing checks whether its work was stopped or its time is over.
const RECHECK: Duration = Duration::from_millis(250);

struct Build {
    id: u64,
    tree: TreeId,
    product: String,
    outputs: Vec<String>,
}

/// A family of a tip round that has yet to build what it needs to be listed.
struct ToBuild {
    id: u64,
    tree: TreeId,
    family: String,
    /// The latest turn among the products it needs.
    turn: u32,
    outputs: Vec<String>,
}

#[derive(Default)]
struct State {
    last: u64,
    builds: Vec<Build>,
    to_build: Vec<ToBuild>,
}

/// The builds that commands of this process have asked for and not yet got, and those that the
/// listings are going to ask for.
#[derive(Default)]
pub(super) struct Underway {
    state: Mutex<State>,
    ended: Condvar,
}

/// The [`ToBuild`] entries of one set of listings. Those left are removed when it is dropped.
#[derive(Default)]
pub(super) struct Expected<'a> {
    underway: Option<&'a Underway>,
    ids: Vec<u64>,
}

/// One entry of [`Underway`], removed when dropped.
pub(super) struct Asked<'a> {
    underway: &'a Underway,
    id: u64,
}

fn overlaps(outputs: &[String], directories: &[String]) -> bool {
    outputs
        .iter()
        .any(|output| directories.iter().any(|dir| outputs_overlap(output, dir)))
}

impl Underway {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn ask(&self, tree: &TreeId, product: &str, outputs: &[String]) -> Asked<'_> {
        let mut state = self.lock();
        state.last += 1;
        let id = state.last;
        state.builds.push(Build {
            id,
            tree: tree.clone(),
            product: product.to_owned(),
            outputs: outputs.to_vec(),
        });
        Asked { underway: self, id }
    }

    /// Waits while `blocker` names something this command must let go first, or until `over`.
    fn wait_while(&self, blocker: impl Fn(&State) -> Option<String>, over: impl Fn() -> bool) {
        let mut waiting = None;
        let mut state = self.lock();
        while let Some(reason) = blocker(&state) {
            if over() {
                return;
            }
            waiting
                .get_or_insert_with(|| {
                    waiting_with_progress(&reason, None, Some(BuildWait::Outputs))
                })
                .update(&reason, None, Some(BuildWait::Outputs));
            state = self
                .ended
                .wait_timeout(state, RECHECK)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }

    /// Waits until no build of `tree` that writes one of `directories` is underway, or until
    /// `over`.
    fn wait(&self, tree: &TreeId, directories: &[String], over: impl Fn() -> bool) {
        let blocker = |state: &State| {
            let build = state
                .builds
                .iter()
                .find(|build| build.tree == *tree && overlaps(&build.outputs, directories))?;
            Some(format!(
                "the build of {} in {tree} before listing",
                build.product
            ))
        };
        self.wait_while(blocker, over);
    }

    /// Removes the [`ToBuild`] entries that `gone` picks.
    fn built(&self, gone: impl Fn(&ToBuild) -> bool) {
        self.lock().to_build.retain(|entry| !gone(entry));
        self.ended.notify_all();
    }
}

impl Drop for Asked<'_> {
    fn drop(&mut self) {
        self.underway
            .lock()
            .builds
            .retain(|build| build.id != self.id);
        self.underway.ended.notify_all();
    }
}

impl Drop for Expected<'_> {
    fn drop(&mut self) {
        if let Some(underway) = self.underway {
            underway.built(|entry| self.ids.contains(&entry.id));
        }
    }
}

fn stopped() -> bool {
    crate::steps::current().is_some_and(|work| work.cancelled())
}

impl Checks {
    /// Records that a command asks for `product`, until the result is dropped.
    pub(super) fn asking_for(&self, tree: &TreeId, product: &str) -> Option<Asked<'_>> {
        let outputs = &self.settings.manifest.products.get(product)?.outputs;
        Some(self.builds_underway.ask(tree, product, outputs))
    }

    /// Records, before any of them asks, that each of `families` (a name and the products it
    /// needs to be listed) is going to build in `tree`, until [`Checks::built_for`] says it has
    /// or the result is dropped.
    pub(super) fn expect_builds<'a>(
        &self,
        tree: &TreeId,
        families: impl Iterator<Item = (&'a str, &'a [String])>,
    ) -> Expected<'_> {
        let mut state = self.builds_underway.lock();
        let mut ids = Vec::new();
        for (family, needs) in families {
            let products = needs
                .iter()
                .filter_map(|p| self.settings.manifest.products.get(p));
            let turn = products.clone().map(|p| p.round_turn).max().unwrap_or(0);
            let outputs: Vec<String> = products.flat_map(|p| p.outputs.clone()).collect();
            if outputs.is_empty() {
                continue;
            }
            state.last += 1;
            let id = state.last;
            ids.push(id);
            state.to_build.push(ToBuild {
                id,
                tree: tree.clone(),
                family: family.to_owned(),
                turn,
                outputs,
            });
        }
        Expected {
            underway: Some(&self.builds_underway),
            ids,
        }
    }

    /// `family` has built what it needs in `tree`.
    pub(super) fn built_for(&self, tree: &TreeId, family: &str) {
        self.builds_underway
            .built(|entry| entry.tree == *tree && entry.family == family);
    }

    /// Waits for the families with an earlier turn that have yet to build in the directories
    /// that `needs` write. The caller holds no product, so none of them waits for it, and a
    /// family only ever waits for earlier turns, so no two wait for each other.
    pub(super) fn wait_for_turn(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        family: &str,
        needs: &[String],
        packages: &[String],
    ) {
        if super::products::all_current(ctx, tree, needs, packages) {
            return;
        }
        let later: Vec<_> = needs
            .iter()
            .filter_map(|p| self.settings.manifest.products.get(p))
            .filter(|p| p.round_turn > 0)
            .collect();
        let Some(turn) = later.iter().map(|p| p.round_turn).max() else {
            return;
        };
        let directories: Vec<String> = later.iter().flat_map(|p| p.outputs.clone()).collect();
        let blocker = |state: &State| {
            let entry = state.to_build.iter().find(|entry| {
                entry.tree == tree.id
                    && entry.family != family
                    && entry.turn < turn
                    && overlaps(&entry.outputs, &directories)
            })?;
            Some(format!(
                "the builds of {} in {} to go first",
                entry.family, tree.id
            ))
        };
        self.builds_underway
            .wait_while(blocker, || stopped() || tree.listing_expired(ctx));
    }

    /// Waits for the builds asked for of the directories a listing with `access` reads.
    pub(super) fn let_builds_go_first(&self, ctx: &Context, tree: &OpenTree, access: &Access) {
        if let Access::Read {
            directories,
            crates,
            ..
        } = access
        {
            let own: Vec<String> = directories
                .iter()
                .filter(|dir| !crates.iter().any(|c| outputs_overlap(c, dir)))
                .cloned()
                .collect();
            if own.is_empty() {
                return;
            }
            self.builds_underway
                .wait(&tree.id, &own, || stopped() || tree.listing_expired(ctx));
        }
    }
}
