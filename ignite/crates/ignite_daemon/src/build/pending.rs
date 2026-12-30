//! Combine program targets or package subsets already waiting on an overlapping writer. There is no
//! delay to gather requests. The owner pays once and the other callers find their
//! exact stamps after publication. A failed union cannot blame any one package.
//!
//! A program's build looks for such requests again when its cores come ([`Late`]). It chose its
//! targets before it waited for them, which can take minutes, so a request for a sibling program
//! that came meanwhile used to start a second Cargo command for the same libraries.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs::File;
use std::path::PathBuf;
use std::sync::{Arc, Weak};

use ignite_core::ids::TreeId;
use ignite_core::traits::{BuildFor, BuildResult, Reserve};

use super::flight::is_prebuild;
use super::store::Change;
use super::{BuildManager, Plan, State, lock, programs};
use crate::steps::{self, Activity, Work};

#[derive(Default)]
pub(super) struct Pending {
    requests: Vec<Weak<Waiting>>,
    /// The lock file of each output directory a build of this process holds.
    pub(super) writers: HashMap<PathBuf, Weak<File>>,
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

impl Waiting {
    fn new(plan: &Plan, retry: bool) -> Self {
        Self {
            plan: plan.clone(),
            work: work(),
            activity: steps::current(),
            retry,
        }
    }

    /// Whether one Cargo command can answer this request and one for `plan` that `owner` makes.
    fn combines(&self, plan: &Plan, retry: bool, owner: &Work) -> bool {
        self.retry == retry
            && self.work == *owner
            && self.plan.reserve == plan.reserve
            && self.plan.sweep_cores == plan.sweep_cores
            && if plan.request.packages.is_empty() {
                program_pair(plan, &self.plan)
            } else {
                compatible(plan, &self.plan)
            }
    }

    /// Whether the build of this program will also make `plan`'s, which the calling thread asks
    /// for, if it has not started yet.
    pub(super) fn takes_in(&self, plan: &Plan, retry: bool) -> bool {
        eligible(plan) && self.combines(plan, retry, &work())
    }
}

/// Where a program's build puts the requests it finds when its cores come.
pub(super) struct Late<'a> {
    pub(super) group: &'a RefCell<Option<Group>>,
    pub(super) retry: bool,
}

impl Late<'_> {
    /// Looks for requests to take in, and returns the arguments that build them too.
    pub(super) fn collect(&self, manager: &BuildManager, plan: &Plan) -> Option<Vec<String>> {
        *self.group.borrow_mut() = manager.collect_pending(plan, self.retry);
        self.combined().map(|plan| plan.args)
    }

    /// The plan of the command that ran, when it took in other requests.
    pub(super) fn combined(&self) -> Option<Plan> {
        Some(self.group.borrow().as_ref()?.combined.clone())
    }
}

fn eligible(plan: &Plan) -> bool {
    plan.measurement.is_none()
        && (!plan.request.packages.is_empty() || programs::binary(plan).is_some())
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
        let waiting = Arc::new(Waiting::new(plan, retry));
        self.requests.push(Arc::downgrade(&waiting));
        Some(waiting)
    }

    /// What lets requests for sibling programs wait for the build of `plan`. `None` for a
    /// program that has to build alone, and for a build of anything else.
    pub(super) fn program(&self, plan: &Plan, retry: bool) -> Option<Waiting> {
        (eligible(plan) && programs::binary(plan).is_some() && !self.solo.contains(&plan.request))
            .then(|| Waiting::new(plan, retry))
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
                other.combines(plan, retry, &owner)
                    && !self.solo.contains(&other.plan.request)
                    && held.get(&other.plan.request) != Some(&other.plan.hash)
                    && (retry
                        || failed
                            .get(&other.plan.request)
                            .is_none_or(|(hash, _)| *hash != other.plan.hash))
                    && !other.activity.as_ref().is_some_and(|a| a.cancelled())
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

fn program_pair(a: &Plan, b: &Plan) -> bool {
    a.request.tree == b.request.tree
        && a.path == b.path
        && a.cargo_state == b.cargo_state
        && programs::siblings(a, b)
}

pub(super) struct Group {
    combined: Plan,
    members: Vec<Plan>,
    succeeded: bool,
}

impl BuildManager {
    /// Registers known program and package requests before concurrent callers start.
    /// The first Cargo invocation can combine compatible requests without waiting.
    pub(super) fn stage_pending_requests(
        &self,
        tree: &TreeId,
        requests: &[(String, Vec<String>, BuildFor)],
    ) -> Vec<Arc<Waiting>> {
        // A timed train can list required and optional families concurrently
        // in one tree. Each list may name just one program. Keep it pending
        // for the other list while its caller holds the guard.
        let round_program = |who: &BuildFor| who.reserve == Some(Reserve::TipRound);
        if let [(_, packages, who)] = requests
            && (!packages.is_empty() || !round_program(who))
        {
            return Vec::new();
        }
        // Whole requests can only combine across distinct standalone programs.
        let programs: BTreeSet<_> = requests
            .iter()
            .filter(|(_, packages, _)| packages.is_empty())
            .map(|(name, _, _)| name)
            .collect();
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
        let mut across_lists = false;
        for (product, packages, who) in requests {
            if (packages.is_empty() && programs.len() < 2 && !round_program(who))
                || !packages.is_empty()
                    && by_product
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
            plan.sweep_cores = who.sweep();
            if self.is_current(&plan) || self.restores_programs(&plan) {
                continue;
            }
            if programs::binary(&plan).is_some() {
                across_lists |= round_program(who);
                planned.push((plan, who.retry_failure));
                continue;
            }
            if self.whole_current(tree, product) {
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
        if distinct.len() < 2 && !across_lists {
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
                && (member.request.packages.is_empty()
                    || !self.covered_by_packages(member, &member.request.packages))
        });
        if members.is_empty() || !current(plan) {
            return None;
        }
        if programs::binary(plan).is_some() {
            let mut combined = plan.clone();
            for member in &members {
                let name = programs::binary(member)?;
                combined.args.extend(["--bin".into(), name.to_owned()]);
            }
            return Some(Group {
                combined,
                members,
                succeeded: false,
            });
        }
        let mut packages = plan.request.packages.clone();
        for member in &members {
            // A build that ended since the member queued may have made some of its packages.
            let built = self.covered_packages(member, &member.request.packages);
            let missing = member.request.packages.iter();
            packages.extend(missing.filter(|p| !built.contains(*p)).cloned());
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
        combined.sweep_cores = plan.sweep_cores;
        Some(Group {
            combined,
            members,
            succeeded: false,
        })
    }
}

pub(super) fn run_group(
    plan: &Plan,
    group: &RefCell<Option<Group>>,
    mut run: impl FnMut(&Plan) -> (BuildResult, bool),
    stopped: &dyn Fn() -> bool,
) -> (BuildResult, bool) {
    let planned = group.borrow().as_ref().map(|group| group.combined.clone());
    let (combined, remember) = run(planned.as_ref().unwrap_or(plan));
    // The command may have taken in requests just before it started.
    let usage = {
        let mut group = group.borrow_mut();
        let Some(group) = group.as_mut() else {
            return (combined, remember);
        };
        let BuildResult::Failed { usage, .. } = &combined else {
            group.succeeded = true;
            return (combined, false);
        };
        *usage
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
    /// Copy each additional binary under its standalone hash while the writer
    /// still holds the outputs. The ordinary build path publishes the owner.
    pub(super) fn publish_programs(&self, manager: &BuildManager) {
        if self.succeeded && !self.combined.product.programs.is_empty() {
            for member in &self.members {
                manager.publish_program(member);
            }
        }
    }

    pub(super) fn publish(self, manager: &BuildManager, state: &mut State, built: bool) {
        if !self.succeeded {
            state
                .pending
                .solo
                .extend(self.members.iter().map(|plan| plan.request.clone()));
        }
        // A failed combined link says nothing about the individual programs.
        // A successful one only counts for programs we copied above.
        if !self.combined.product.programs.is_empty() {
            return;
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
