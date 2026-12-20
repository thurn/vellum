//! Combine package subsets already waiting on an overlapping writer. There is no
//! delay to gather requests. The owner pays once and the other callers find their
//! exact stamps after publication. A failed union cannot blame any one package.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Weak};

use ignite_core::ids::TreeId;
use ignite_core::protocol::Class;
use ignite_core::traits::{BuildFor, BuildResult, Reserve};

use super::flight::{STOP_RECHECK, is_prebuild};
use super::store::Change;
use super::{BuildManager, Plan, State, lock};
use crate::steps::{self, Activity, Work};

#[derive(Default)]
pub(super) struct Pending {
    requests: Vec<Weak<Waiting>>,
    writers: HashMap<PathBuf, Weak<File>>,
    /// Requests that were in a failed union. Each builds alone once, so one
    /// broken package does not fail a fresh union for every later waiter.
    solo: HashSet<super::Request>,
}

/// Only the caller keeps this alive while waiting, so a stopped thread or
/// unwinding request cannot leave a package permanently queued.
pub(super) struct Waiting {
    plan: Plan,
    work: Work,
    activity: Option<Arc<Activity>>,
    retry: bool,
}

fn eligible(plan: &Plan) -> bool {
    plan.measurement.is_none()
        && !plan.request.packages.is_empty()
        && plan.args.first().is_some_and(|arg| arg == "cargo")
        && !plan.product.outputs.is_empty()
        && !steps::current().as_deref().is_some_and(is_prebuild)
}

fn work() -> Work {
    Work {
        ticket: steps::ticket(),
        class: steps::class(),
        session: steps::session(),
        ..Work::default()
    }
}

impl Pending {
    pub(super) fn queue(&mut self, plan: &Plan, retry: bool) -> Option<Arc<Waiting>> {
        if !eligible(plan) {
            return None;
        }
        self.requests.retain(|entry| entry.strong_count() != 0);
        let waiting = Arc::new(Waiting {
            plan: plan.clone(),
            work: work(),
            activity: steps::current(),
            retry,
        });
        self.requests.push(Arc::downgrade(&waiting));
        Some(waiting)
    }

    fn candidates(
        &self,
        plan: &Plan,
        retry: bool,
        held: &HashMap<super::Request, ignite_core::ids::InputHash>,
        failed: &HashMap<super::Request, (ignite_core::ids::InputHash, PathBuf)>,
    ) -> Vec<Plan> {
        let owner = work();
        self.requests
            .iter()
            .filter_map(Weak::upgrade)
            .filter(|other| {
                other.retry == retry
                    && !self.solo.contains(&other.plan.request)
                    && held.get(&other.plan.request) != Some(&other.plan.hash)
                    && (retry
                        || failed
                            .get(&other.plan.request)
                            .is_none_or(|(hash, _)| *hash != other.plan.hash))
                    && other.work == owner
                    && !other.activity.as_ref().is_some_and(|a| a.cancelled())
                    && other.plan.reserve == plan.reserve
                    && other.plan.scheduled_reserve == plan.scheduled_reserve
                    && compatible(plan, &other.plan)
            })
            .map(|other| other.plan.clone())
            .collect()
    }
}

// Compare the literal command template, including the position of each flag.
// The identical product also fixes the working directory, outputs, exclusions,
// declared input patterns and resource policy.
pub(super) fn compatible(a: &Plan, b: &Plan) -> bool {
    a.measurement.is_none()
        && b.measurement.is_none()
        && a.request.tree == b.request.tree
        && a.path == b.path
        && a.product == b.product
        && a.cargo_state == b.cargo_state
        && a.exclude == b.exclude
}

pub(super) struct Group {
    combined: Plan,
    members: Vec<Plan>,
    succeeded: bool,
}

impl BuildManager {
    /// Registers known upcoming package requests for `tree` before concurrent callers start, so
    /// the first Cargo invocation can combine compatible disjoint subsets without waiting.
    pub(super) fn stage_pending_requests(
        &self,
        tree: &TreeId,
        requests: &[(String, Vec<String>, BuildFor)],
    ) -> Vec<Arc<Waiting>> {
        if requests.len() < 2 {
            return Vec::new();
        }
        // Only plan products that have at least two distinct non-empty package selections.
        let mut by_product: HashMap<&str, BTreeSet<Vec<String>>> = HashMap::new();
        for (product, packages, _) in requests {
            if packages.is_empty() {
                continue;
            }
            let mut sorted = packages.clone();
            sorted.sort();
            sorted.dedup();
            by_product
                .entry(product.as_str())
                .or_default()
                .insert(sorted);
        }
        let mut planned = Vec::new();
        for (product, packages, who) in requests {
            if packages.is_empty()
                || by_product
                    .get(product.as_str())
                    .is_none_or(|sets| sets.len() < 2)
            {
                continue;
            }
            let Ok(mut plan) = self.plan(tree, product, packages) else {
                continue;
            };
            if !eligible(&plan) {
                continue;
            }
            plan.reserve = who.reserve;
            plan.scheduled_reserve =
                who.class == Class::Idle && who.reserve == Some(Reserve::TipRound);
            if self.whole_current(tree, product) || self.is_current(&plan) {
                continue;
            }
            let covered = self.covered_packages(&plan, packages);
            if covered.len() == plan.request.packages.len() {
                continue;
            }
            if !covered.is_empty()
                && let Some(narrow) = self.narrow_plan(&plan, &covered)
            {
                plan = narrow;
            }
            if !who.retry_failure
                && lock(&self.state)
                    .failed
                    .get(&plan.request)
                    .is_some_and(|(hash, _)| *hash == plan.hash)
            {
                continue;
            }
            if !self
                .differing_features(&plan)
                .is_ok_and(|differing| differing.is_empty())
            {
                continue;
            }
            planned.push((plan, who.retry_failure));
        }
        let distinct: BTreeSet<_> = planned.iter().map(|(plan, _)| &plan.request).collect();
        if distinct.len() < 2 {
            return Vec::new();
        }
        let mut state = lock(&self.state);
        planned
            .into_iter()
            .filter_map(|(plan, retry)| state.pending.queue(&plan, retry))
            .collect()
    }

    pub(super) fn collect_pending(&self, plan: &Plan, retry: bool) -> Option<Group> {
        if !eligible(plan) {
            return None;
        }
        let mut members = {
            let mut state = lock(&self.state);
            if state.pending.solo.remove(&plan.request) {
                return None;
            }
            state
                .pending
                .candidates(plan, retry, &state.held, &state.failed)
        };
        members.sort_by(|a, b| a.request.cmp(&b.request));
        members.dedup_by(|a, b| a.request == b.request && a.hash == b.hash);
        if members.is_empty() {
            return None;
        }

        // Read files and compare Cargo features outside the state mutex. Never
        // transfer a success to a waiter whose source changed in the meantime.
        let current = |old: &Plan| {
            let req = &old.request;
            self.plan(&req.tree, &req.product, &req.packages)
                .is_ok_and(|new| {
                    new.hash == old.hash && new.request == *req && compatible(old, &new)
                })
        };
        members.retain(|member| {
            member.request != plan.request
                && current(member)
                && !self.is_current(member)
                && !self.covered_by_packages(member, &member.request.packages)
        });
        if members.is_empty() || !current(plan) {
            return None;
        }
        let mut packages = plan.request.packages.clone();
        for member in &members {
            packages.extend(member.request.packages.iter().cloned());
        }
        packages.sort();
        packages.dedup();
        let mut combined = self
            .plan(&plan.request.tree, &plan.request.product, &packages)
            .ok()?;
        if !compatible(plan, &combined)
            || combined.request.packages != packages
            || !self.differing_features(&combined).ok()?.is_empty()
        {
            return None;
        }
        combined.reserve = plan.reserve;
        combined.scheduled_reserve = plan.scheduled_reserve;
        Some(Group {
            combined,
            members,
            succeeded: false,
        })
    }
}

pub(super) fn run_group(
    plan: &Plan,
    group: Option<&mut Group>,
    mut run: impl FnMut(&Plan) -> (BuildResult, bool),
    stopped: &dyn Fn() -> bool,
) -> (BuildResult, bool) {
    let Some(group) = group else {
        return run(plan);
    };
    let (combined, _) = run(&group.combined);
    let BuildResult::Failed { usage, .. } = combined else {
        group.succeeded = true;
        return (combined, false);
    };
    if stopped() {
        return (combined, false);
    }
    // Retry just the owner's request. The waiters still have their own flights
    // to run. Charge the failed attempt once, even if this package succeeds.
    let (mut result, remember) = run(plan);
    match &mut result {
        BuildResult::Built { usage: own, .. } | BuildResult::Failed { usage: own, .. } => {
            *own = super::repair::add_usage(&usage, own);
        }
        BuildResult::Current => {}
    }
    (result, remember)
}

impl Group {
    pub(super) fn publish(self, manager: &BuildManager, state: &mut State, built: bool) {
        if !self.succeeded {
            state
                .pending
                .solo
                .extend(self.members.iter().map(|plan| plan.request.clone()));
        }
        for plan in self.members.into_iter().chain([self.combined]) {
            let request = plan.request;
            let change = if built && self.succeeded {
                state.failed.remove(&request);
                state.hold(request.clone(), plan.hash.clone());
                Change::Held
            } else {
                state.held.remove(&request);
                Change::NotHeld
            };
            manager.store_change(&request, &plan.hash, &change);
        }
    }
}

/// The tree's command lock is shared by a build and its supervisor, which
/// keeps cleanup out during daemon restarts. This companion lock distinguishes
/// readers of published products from commands replacing them.
pub(crate) fn product_lock(tree: &Path) -> io::Result<File> {
    let name = tree
        .file_name()
        .ok_or_else(|| io::Error::other("tree has no name"))?;
    let mut file = std::ffi::OsString::from(".");
    file.push(name);
    file.push(".products.lock");
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(tree.with_file_name(file))
}

impl BuildManager {
    // The flight table has already excluded every overlapping output, so
    // disjoint local writers may share the exclusion of external readers.
    pub(super) fn try_writer(&self, path: &Path) -> io::Result<Option<Arc<File>>> {
        let file = product_lock(path)?;
        let mut state = lock(&self.state);
        let writers = &mut state.pending.writers;
        if let Some(existing) = writers.get(path).and_then(Weak::upgrade) {
            return Ok(Some(existing));
        }
        writers.retain(|_, entry| entry.strong_count() > 0);
        match file.try_lock() {
            Ok(()) => {
                let guard = Arc::new(file);
                writers.insert(path.to_owned(), Arc::downgrade(&guard));
                Ok(Some(guard))
            }
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(error),
        }
    }

    pub(super) fn writer(
        &self,
        plan: &Plan,
        stopped: &dyn Fn() -> bool,
    ) -> io::Result<Option<Arc<File>>> {
        if !self.tracks_compiled_outputs(plan) {
            return Ok(None);
        }
        let mut waiting = None;
        while !stopped() {
            if let Some(guard) = self.try_writer(&plan.path)? {
                return Ok(Some(guard));
            }
            waiting.get_or_insert_with(|| {
                steps::waiting(format!(
                    "published products in use in {}",
                    plan.request.tree
                ))
            });
            std::thread::sleep(STOP_RECHECK);
        }
        Err(io::Error::other("stopped waiting for published products"))
    }
}
