//! Compatible Cargo builds on the same tree can supply the outputs for a
//! later subset or overlapping selection.
//! A build also records each package's inputs, so a tip advance that changes one
//! package need not expire the other packages that command built.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use ignite_core::ids::Oid;
use ignite_core::inputs::{self, CrateGraph};
use ignite_core::manifest::{InputPattern, Product};

use super::{
    BuildManager, HashMap, InputHash, PACKAGES, Plan, Request, State, TreeId, cargo, hash_of, lock,
    pending, repair,
};

/// The input snapshot from planning the actual command, before Cargo starts.
pub(super) struct Inputs {
    graph: Arc<CrateGraph>,
    tracked: Vec<String>,
    ids: Vec<(String, Oid)>,
}

impl Inputs {
    pub(super) fn new(
        product: &Product,
        graph: Arc<CrateGraph>,
        tracked: Vec<String>,
        ids: Vec<(String, Oid)>,
    ) -> Option<Self> {
        (product.programs.is_empty()
            && !product.outputs.is_empty()
            && product.inputs.contains(&InputPattern::CrateClosure)
            && product
                .build
                .split_whitespace()
                .any(|word| word == PACKAGES)
            && (product.reuse_packages || test_build(&product.build)))
        .then_some(Self {
            graph,
            tracked,
            ids,
        })
    }

    fn packages(&self, plan: &Plan) -> Vec<String> {
        if !plan.request.packages.is_empty() {
            return plan.request.packages.clone();
        }
        self.graph
            .dir_packages(plan.product.dir.as_deref().unwrap_or(""))
            .members
            .into_iter()
            .filter(|p| !plan.exclude.contains(&p.name))
            .map(|p| p.name.clone())
            .collect()
    }

    fn hash(&self, plan: &Plan, package: &str) -> Option<InputHash> {
        let package = [package.to_owned()];
        let patterns = cargo::expand(&plan.product, &package, &self.graph).ok()?;
        let paths = inputs::resolve(&patterns, None, &self.graph, &self.tracked).ok()?;
        // Resolve can drop a path under a directory that only another package
        // reads. In that case the snapshot lacks the individual path's ID.
        if paths
            .iter()
            .any(|path| plan.reads.binary_search(path).is_err())
        {
            return None;
        }
        let ids: Vec<_> = paths
            .iter()
            .filter_map(|path| {
                let index = self.ids.binary_search_by(|(name, _)| name.cmp(path)).ok()?;
                Some(self.ids[index].clone())
            })
            .collect();
        let args = cargo::command(&plan.product.build, &package, &plan.exclude);
        let hash = cargo::product_hash(&plan.product, &args, &ids, &[]);
        let mut features = vec![hash.to_string(), plan.cargo_state.to_string()];
        features.extend(plan.exclude.iter().cloned());
        Some(hash_of(&[], &features))
    }
}

struct Stamp {
    build: Arc<(Request, InputHash)>,
    inputs: InputHash,
}

pub(super) struct PackageBuild {
    key: (TreeId, String),
    stamps: BTreeMap<String, Stamp>,
}

/// Keep the search bounded even in a tree with many historical package sets.
/// Record non-empty package selections newest first so a later subset or
/// overlapping selection can verify covering builds with bounded planning.
#[derive(Default)]
pub(super) struct Recent {
    by_product: HashMap<(TreeId, String), Vec<Request>>,
    packages: HashMap<(TreeId, String), BTreeMap<String, Stamp>>,
}

impl Recent {
    pub(super) fn hold_packages(&mut self, build: PackageBuild) {
        self.packages
            .entry(build.key)
            .or_default()
            .extend(build.stamps);
    }

    pub(super) fn forget(&mut self, tree: &TreeId) {
        self.by_product.retain(|(id, _), _| id != tree);
        self.packages.retain(|(id, _), _| id != tree);
    }
}

impl State {
    pub(super) fn hold(&mut self, request: Request, hash: InputHash) {
        if !request.packages.is_empty() {
            let key = (request.tree.clone(), request.product.clone());
            let recent = self.recent.by_product.entry(key).or_default();
            recent.retain(|other| other != &request);
            recent.insert(0, request.clone());
            recent.truncate(32);
        }
        self.held.insert(request, hash);
    }

    fn covering_candidates(&self, plan: &Plan) -> Vec<Request> {
        let req = &plan.request;
        let recent = self
            .recent
            .by_product
            .get(&(req.tree.clone(), req.product.clone()));
        let mut chosen: Vec<Request> = Vec::new();
        for package in &req.packages {
            if chosen
                .iter()
                .any(|other| other.packages.binary_search(package).is_ok())
            {
                continue;
            }
            if let Some(other) = recent.and_then(|list| {
                list.iter().find(|other| {
                    *other != req
                        && other.packages.binary_search(package).is_ok()
                        && self.held.contains_key(*other)
                })
            }) {
                chosen.push(other.clone());
                continue;
            }
            let single = Request {
                tree: req.tree.clone(),
                product: req.product.clone(),
                packages: vec![package.clone()],
            };
            if single != *req && self.held.contains_key(&single) {
                chosen.push(single);
            }
        }
        chosen
    }
}

impl BuildManager {
    /// Record only the targets of the command that succeeded, including when it
    /// combined several callers. Every stamped package uses workspace features.
    pub(super) fn package_build(&self, plan: &Plan) -> Option<PackageBuild> {
        let inputs = plan.coverage.as_ref()?;
        if !plan.request.packages.is_empty() && !self.equivalent_features(plan) {
            return None;
        }
        let build = Arc::new((plan.request.clone(), plan.hash.clone()));
        let stamps = inputs
            .packages(plan)
            .into_iter()
            .filter_map(|package| {
                let digest = inputs.hash(plan, &package)?;
                Some((
                    package,
                    Stamp {
                        build: Arc::clone(&build),
                        inputs: digest,
                    },
                ))
            })
            .collect();
        Some(PackageBuild {
            key: (plan.request.tree.clone(), plan.request.product.clone()),
            stamps,
        })
    }

    pub(super) fn whole_current(&self, tree: &TreeId, product: &str) -> bool {
        let whole = Request {
            tree: tree.clone(),
            product: product.to_owned(),
            packages: Vec::new(),
        };
        let held = lock(&self.state).held.contains_key(&whole);
        held && self
            .plan(tree, product, &[])
            .is_ok_and(|plan| self.is_current(&plan) || self.restores_programs(&plan))
    }

    pub(super) fn covered_by_packages(&self, plan: &Plan, requested: &[String]) -> bool {
        let covered = self.covered_packages(plan, requested);
        !covered.is_empty() && covered.len() == plan.request.packages.len()
    }

    /// The packages of `plan` that the builds it waited for have made. None when its inputs
    /// changed during the wait, because the plan no longer says what to compare.
    pub(super) fn built_meanwhile(&self, plan: &Plan) -> BTreeSet<String> {
        let req = &plan.request;
        let unchanged = plan.coverage.is_some()
            && !req.packages.is_empty()
            && self
                .plan(&req.tree, &req.product, &req.packages)
                .is_ok_and(|now| now.hash == plan.hash && now.request == *req);
        if !unchanged {
            return BTreeSet::new();
        }
        if self.whole_current(&req.tree, &req.product) && self.equivalent_features(plan) {
            return req.packages.iter().cloned().collect();
        }
        self.covered_packages(plan, &req.packages)
    }

    /// Which packages of `plan` are already built and current under held
    /// compatible Cargo builds on the same tree, with identical Cargo
    /// feature resolution and intact outputs.
    pub(super) fn covered_packages(&self, plan: &Plan, requested: &[String]) -> BTreeSet<String> {
        let packages = &plan.request.packages;
        if plan.measurement.is_some()
            || packages.is_empty()
            || requested.iter().any(|p| packages.binary_search(p).is_err())
            || plan.coverage.is_none()
        {
            return BTreeSet::new();
        }
        let key = (plan.request.tree.clone(), plan.request.product.clone());
        let state = lock(&self.state);
        // The exact request already has an answer, including any saved failure.
        if state.held.get(&plan.request) == Some(&plan.hash)
            || state
                .failed
                .get(&plan.request)
                .is_some_and(|(hash, _)| *hash == plan.hash)
        {
            return BTreeSet::new();
        }
        let candidates = state.covering_candidates(plan);
        let stamps = state.recent.packages.contains_key(&key);
        drop(state);
        if candidates.is_empty() && !stamps {
            return BTreeSet::new();
        }
        if !self.equivalent_features(plan) {
            return BTreeSet::new();
        }
        let mut covered = BTreeSet::new();
        for req in candidates {
            if self.covers_request(plan, &req) {
                for package in &req.packages {
                    if packages.binary_search(package).is_ok() {
                        covered.insert(package.clone());
                    }
                }
            }
        }
        // If a multi-package candidate was stale (for instance an unrelated
        // package in it changed), still check a held single-package build.
        if covered.len() < packages.len() {
            let singles: Vec<Request> = {
                let state = lock(&self.state);
                packages
                    .iter()
                    .filter(|p| !covered.contains(*p))
                    .map(|p| Request {
                        tree: plan.request.tree.clone(),
                        product: plan.request.product.clone(),
                        packages: vec![p.clone()],
                    })
                    .filter(|req| *req != plan.request && state.held.contains_key(req))
                    .collect()
            };
            for req in singles {
                if self.covers_request(plan, &req) {
                    covered.insert(req.packages[0].clone());
                }
            }
        }
        if stamps
            && covered.len() < packages.len()
            && self.outputs_intact(plan)
            && let Some(inputs) = &plan.coverage
        {
            let stamped: Vec<_> = packages
                .iter()
                .filter(|package| !covered.contains(*package))
                .filter(|package| {
                    let Some(hash) = inputs.hash(plan, package) else {
                        return false;
                    };
                    let state = lock(&self.state);
                    state
                        .recent
                        .packages
                        .get(&key)
                        .and_then(|stamps| stamps.get(*package))
                        .is_some_and(|stamp| {
                            let (request, build_hash) = stamp.build.as_ref();
                            state.held.get(request) == Some(build_hash) && hash == stamp.inputs
                        })
                })
                .cloned()
                .collect();
            covered.extend(stamped);
        }
        covered
    }

    /// Reduce a partially covered Cargo build to only its uncovered
    /// packages when Cargo resolves the exact same workspace features for them.
    pub(super) fn narrow_plan(&self, plan: &Plan, covered: &BTreeSet<String>) -> Option<Plan> {
        if covered.is_empty() || covered.len() >= plan.request.packages.len() {
            return None;
        }
        let missing: Vec<String> = plan
            .request
            .packages
            .iter()
            .filter(|p| !covered.contains(*p))
            .cloned()
            .collect();
        if missing.is_empty() {
            return None;
        }
        let mut narrow = self
            .plan(&plan.request.tree, &plan.request.product, &missing)
            .ok()?;
        if narrow.request.packages != missing || !pending::compatible(plan, &narrow) {
            return None;
        }
        narrow.reserve = plan.reserve;
        narrow.sweep_cores = plan.sweep_cores;
        self.equivalent_features(&narrow).then_some(narrow)
    }

    pub(super) fn equivalent_features(&self, plan: &Plan) -> bool {
        self.compare_features(plan)
            .is_ok_and(|features| features.complete && features.differing.is_empty())
    }

    fn covers_request(&self, plan: &Plan, req: &Request) -> bool {
        // Planning and Cargo both need the state mutex. Recheck the held stamp
        // after these calls in case cleanup removed it in the meantime.
        let Ok(mut candidate) = self.plan(&req.tree, &req.product, &req.packages) else {
            return false;
        };
        if candidate.request != *req
            || !pending::compatible(plan, &candidate)
            || !self.is_current(&candidate)
        {
            return false;
        }
        candidate.reserve = plan.reserve;
        candidate.sweep_cores = plan.sweep_cores;
        self.equivalent_features(&candidate)
            && self.outputs_intact(&candidate)
            && self.is_current(&candidate)
    }

    /// Whether every output directory of `plan` holds something and none is marked as damaged.
    pub(super) fn outputs_intact(&self, plan: &Plan) -> bool {
        self.outputs_present(&plan.request.tree, &plan.request.product)
            && plan.product.outputs.iter().all(|dir| {
                matches!(
                    plan.path.join(dir).join(repair::SUSPECT_FILE).try_exists(),
                    Ok(false)
                )
            })
    }
}

// Only accept test compilation commands whose selection and features the
// manager's Cargo tree comparison understands.
pub(super) fn test_build(template: &str) -> bool {
    let words: Vec<_> = template.split_whitespace().collect();
    let (["cargo", "test", args @ ..] | ["cargo", "nextest", "run", args @ ..]) = words.as_slice()
    else {
        return false;
    };
    args.contains(&"--no-run")
        && args.iter().all(|arg| {
            matches!(
                *arg,
                "--no-run" | "--locked" | "--cargo-quiet" | "--tests" | super::PACKAGES
            )
        })
}
