//! Lets a tip round's builds finish before a listing reads the directories they write.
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

/// The builds that commands of this process have asked for and not yet got.
#[derive(Default)]
pub(super) struct Underway {
    builds: Mutex<(u64, Vec<Build>)>,
    ended: Condvar,
}

/// One entry of [`Underway`], removed when dropped.
pub(super) struct Asked<'a> {
    underway: &'a Underway,
    id: u64,
}

impl Underway {
    fn lock(&self) -> MutexGuard<'_, (u64, Vec<Build>)> {
        self.builds.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn ask(&self, tree: &TreeId, product: &str, outputs: &[String]) -> Asked<'_> {
        let mut builds = self.lock();
        builds.0 += 1;
        let id = builds.0;
        builds.1.push(Build {
            id,
            tree: tree.clone(),
            product: product.to_owned(),
            outputs: outputs.to_vec(),
        });
        Asked { underway: self, id }
    }

    /// Waits until no build of `tree` that writes one of `directories` is underway, or until
    /// `over`.
    fn wait(&self, tree: &TreeId, directories: &[String], over: impl Fn() -> bool) {
        let mut waiting = None;
        let mut builds = self.lock();
        while let Some(build) = builds.1.iter().find(|build| {
            build.tree == *tree
                && build
                    .outputs
                    .iter()
                    .any(|output| directories.iter().any(|dir| outputs_overlap(output, dir)))
        }) {
            if over() {
                return;
            }
            let reason = format!("the build of {} in {tree} before listing", build.product);
            waiting
                .get_or_insert_with(|| {
                    waiting_with_progress(&reason, None, Some(BuildWait::Outputs))
                })
                .update(&reason, None, Some(BuildWait::Outputs));
            builds = self
                .ended
                .wait_timeout(builds, RECHECK)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }
}

impl Drop for Asked<'_> {
    fn drop(&mut self) {
        self.underway.lock().1.retain(|build| build.id != self.id);
        self.underway.ended.notify_all();
    }
}

impl Checks {
    /// Records that a command asks for `product`, until the result is dropped.
    pub(super) fn asking_for(&self, tree: &TreeId, product: &str) -> Option<Asked<'_>> {
        let outputs = &self.settings.manifest.products.get(product)?.outputs;
        Some(self.builds_underway.ask(tree, product, outputs))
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
            let stopped = || crate::steps::current().is_some_and(|work| work.cancelled());
            self.builds_underway
                .wait(&tree.id, &own, || stopped() || tree.listing_expired(ctx));
        }
    }
}
