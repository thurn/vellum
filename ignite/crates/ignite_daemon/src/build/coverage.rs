//! A larger Cargo test build can supply the binaries for a smaller selection.
//! Only the larger request's own fresh input hash can validate its held build.

use super::{
    BuildManager, HashMap, InputHash, InputPattern, Plan, Request, State, TreeId, lock, pending,
    repair,
};

/// Keep the search bounded even in a tree with many historical package sets.
/// Try only one covering request, newest first. A stale hint costs one plan.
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
        if request.packages.len() > 1 {
            let key = (request.tree.clone(), request.product.clone());
            let recent = self.recent.by_product.entry(key).or_default();
            recent.retain(|other| other != &request);
            recent.insert(0, request.clone());
            recent.truncate(8);
        }
        self.held.insert(request, hash);
    }

    fn covering_request(&self, plan: &Plan) -> Option<Request> {
        let req = &plan.request;
        if self.held.get(req) == Some(&plan.hash)
            || self
                .failed
                .get(req)
                .is_some_and(|(hash, _)| *hash == plan.hash)
        {
            return None;
        }
        self.recent
            .by_product
            .get(&(req.tree.clone(), req.product.clone()))?
            .iter()
            .find(|other| {
                let set = &other.packages;
                set.len() > req.packages.len()
                    && req.packages.iter().all(|p| set.binary_search(p).is_ok())
                    && self.held.contains_key(*other)
            })
            .cloned()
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
            .is_ok_and(|plan| self.is_current(&plan))
    }

    pub(super) fn covered_by_packages(&self, plan: &Plan, requested: &[String]) -> bool {
        let packages = &plan.request.packages;
        if plan.measurement.is_some()
            || packages.is_empty()
            || requested.iter().any(|p| packages.binary_search(p).is_err())
            || !plan.product.inputs.contains(&InputPattern::CrateClosure)
            || plan.product.outputs.is_empty()
            || !test_build(&plan.product.build)
        {
            return false;
        }
        let Some(req) = lock(&self.state).covering_request(plan) else {
            return false;
        };
        // Planning and Cargo both need the state mutex. Recheck the held stamp
        // after these calls in case cleanup removed it in the meantime.
        let Ok(mut larger) = self.plan(&req.tree, &req.product, &req.packages) else {
            return false;
        };
        if larger.request != req || !pending::compatible(plan, &larger) || !self.is_current(&larger)
        {
            return false;
        }
        larger.reserve = plan.reserve;
        larger.scheduled_reserve = plan.scheduled_reserve;
        let equivalent = |p| {
            self.compare_features(p)
                .is_ok_and(|features| features.complete && features.differing.is_empty())
        };
        equivalent(plan)
            && equivalent(&larger)
            && self.outputs_present(&req.tree, &req.product)
            && plan.product.outputs.iter().all(|dir| {
                matches!(
                    plan.path.join(dir).join(repair::SUSPECT_FILE).try_exists(),
                    Ok(false)
                )
            })
            && self.is_current(&larger)
    }
}

// Only accept test compilation commands whose selection and features the
// manager's Cargo tree comparison understands.
fn test_build(template: &str) -> bool {
    let words: Vec<_> = template.split_whitespace().collect();
    let (["cargo", "test", args @ ..] | ["cargo", "nextest", "run", args @ ..]) = words.as_slice()
    else {
        return false;
    };
    args.contains(&"--no-run")
        && args.iter().all(|arg| {
            matches!(
                *arg,
                "--no-run" | "--locked" | "--cargo-quiet" | super::PACKAGES
            )
        })
}
