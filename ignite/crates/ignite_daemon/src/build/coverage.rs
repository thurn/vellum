//! A larger Cargo test build, or several compatible builds on the same tree,
//! can supply the binaries for a later subset or overlapping selection.
//! Only each covering request's own fresh input hash can validate its held build.

use std::collections::BTreeSet;

use super::{
    BuildManager, HashMap, InputHash, InputPattern, Plan, Request, State, TreeId, lock, pending,
    repair,
};

/// Keep the search bounded even in a tree with many historical package sets.
/// Record non-empty package selections newest first so a later subset or
/// overlapping selection can verify covering builds with bounded planning.
#[derive(Default)]
pub(super) struct Recent {
    by_product: HashMap<(TreeId, String), Vec<Request>>,
}

impl Recent {
    pub(super) fn forget(&mut self, tree: &TreeId) {
        self.by_product.retain(|(id, _), _| id != tree);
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
        if self.held.get(req) == Some(&plan.hash)
            || self
                .failed
                .get(req)
                .is_some_and(|(hash, _)| *hash == plan.hash)
        {
            return Vec::new();
        }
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

    /// Which packages of `plan` are already built and current under held
    /// compatible Cargo test builds on the same tree, with identical Cargo
    /// feature resolution and intact outputs.
    pub(super) fn covered_packages(&self, plan: &Plan, requested: &[String]) -> BTreeSet<String> {
        let packages = &plan.request.packages;
        if plan.measurement.is_some()
            || packages.is_empty()
            || requested.iter().any(|p| packages.binary_search(p).is_err())
            || !plan.product.inputs.contains(&InputPattern::CrateClosure)
            || plan.product.outputs.is_empty()
            || !test_build(&plan.product.build)
        {
            return BTreeSet::new();
        }
        let candidates = lock(&self.state).covering_candidates(plan);
        if candidates.is_empty() {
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
        covered
    }

    /// Reduce a partially covered Cargo test build to only its uncovered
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
