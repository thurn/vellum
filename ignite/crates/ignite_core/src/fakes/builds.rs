//! [`FakeBuilds`]: builds that succeed and remember what was asked for.

use std::collections::{BTreeSet, HashMap};
use std::sync::Mutex;

use crate::ids::TreeId;
use crate::protocol::Usage;
use crate::traits::{BuildFor, BuildResult, Builds};

use super::lock;

/// Builds that succeed the first time a (tree, product) is asked for and are current after.
#[derive(Debug, Default)]
pub struct FakeBuilds {
    scripted: Mutex<HashMap<(TreeId, String), BuildResult>>,
    once: Mutex<HashMap<(TreeId, String), BuildResult>>,
    built: Mutex<Vec<(TreeId, String, Vec<String>)>>,
    whom: Mutex<Vec<(String, BuildFor)>>,
    never_built: Mutex<Vec<(TreeId, String)>>,
    forgotten: Mutex<Vec<TreeId>>,
    held: Mutex<Vec<(TreeId, String)>>,
    releases: Mutex<usize>,
    selections: Mutex<HashMap<(TreeId, String), Vec<String>>>,
}

impl FakeBuilds {
    /// The trees whose builds the caller said were deleted, in order.
    pub fn forgotten(&self) -> Vec<TreeId> {
        lock(&self.forgotten).clone()
    }

    /// How many deletions of build outputs ran through [`Builds::releasing`].
    pub fn releases(&self) -> usize {
        *lock(&self.releases)
    }

    /// Makes `tree` report that it has never built `product`, until it is asked to build it.
    /// Every other product counts as built before.
    pub fn never_built(&self, tree: &TreeId, product: &str) {
        lock(&self.never_built).push((tree.clone(), product.to_owned()));
    }

    /// Makes [`Builds::held_in`] name `product` for `tree`, whatever directories are asked
    /// about.
    pub fn hold(&self, tree: &TreeId, product: &str) {
        lock(&self.held).push((tree.clone(), product.to_owned()));
    }

    /// Answers every later request for `product` in `tree` with `result`.
    pub fn script(&self, tree: &TreeId, product: &str, result: BuildResult) {
        lock(&self.scripted).insert((tree.clone(), product.to_owned()), result);
    }

    /// Answers only the next request for `product` in `tree` with `result`.
    pub fn script_once(&self, tree: &TreeId, product: &str, result: BuildResult) {
        lock(&self.once).insert((tree.clone(), product.to_owned()), result);
    }

    /// Makes [`Builds::selected`] answer `packages` for every later ask about `product` in
    /// `tree`, whatever packages are asked for. An empty list stands for the whole workspace,
    /// as when the subset's features differ from the whole workspace's.
    pub fn script_selected(&self, tree: &TreeId, product: &str, packages: &[&str]) {
        lock(&self.selections).insert(
            (tree.clone(), product.to_owned()),
            packages.iter().map(|&p| p.to_owned()).collect(),
        );
    }

    /// Every request so far: tree, product and packages.
    pub fn requests(&self) -> Vec<(TreeId, String, Vec<String>)> {
        lock(&self.built).clone()
    }

    /// Every request made through `ensure_for`: the product and whom it was built for.
    pub fn requests_for(&self) -> Vec<(String, BuildFor)> {
        lock(&self.whom).clone()
    }
}

impl Builds for FakeBuilds {
    fn releasing(&self, _: &std::path::Path, release: &mut dyn FnMut()) {
        *lock(&self.releases) += 1;
        release();
    }

    fn forget(&self, tree: &TreeId) {
        lock(&self.forgotten).push(tree.clone());
        lock(&self.held).retain(|(t, _)| t != tree);
    }

    fn selected(&self, tree: &TreeId, product: &str, packages: &[String]) -> Vec<String> {
        lock(&self.selections)
            .get(&(tree.clone(), product.to_owned()))
            .cloned()
            .unwrap_or_else(|| packages.to_vec())
    }

    fn held_in(&self, tree: &TreeId, _dirs: &[String]) -> BTreeSet<String> {
        lock(&self.held)
            .iter()
            .filter(|(t, _)| t == tree)
            .map(|(_, p)| p.clone())
            .collect()
    }

    fn copy_held(&self, from: &TreeId, to: &TreeId, dirs: &[String]) {
        for product in self.held_in(from, dirs) {
            self.hold(to, &product);
        }
    }

    fn current(&self, tree: &TreeId, product: &str, packages: &[String]) -> bool {
        let key = (tree.clone(), product.to_owned());
        if let Some(result) = lock(&self.scripted).get(&key) {
            return matches!(result, BuildResult::Current);
        }
        // As in the real builder, a build of some packages covers any subset of them.
        lock(&self.built).iter().any(|(t, p, pkgs)| {
            t == tree
                && p == product
                && (pkgs.is_empty()
                    || pkgs == packages
                    || !packages.is_empty() && packages.iter().all(|name| pkgs.contains(name)))
        })
    }

    fn has_built(&self, tree: &TreeId, product: &str) -> bool {
        let never = lock(&self.never_built)
            .iter()
            .any(|(t, p)| t == tree && p == product);
        !never
            || lock(&self.built)
                .iter()
                .any(|(t, p, _)| t == tree && p == product)
    }

    fn ensure_for(
        &self,
        tree: &TreeId,
        product: &str,
        pkgs: &[String],
        who: &BuildFor,
    ) -> BuildResult {
        lock(&self.whom).push((product.to_owned(), who.clone()));
        self.ensure(tree, product, pkgs)
    }

    fn ensure(&self, tree: &TreeId, product: &str, packages: &[String]) -> BuildResult {
        let mut built = lock(&self.built);
        let key = (tree.clone(), product.to_owned());
        if let Some(result) = lock(&self.once).remove(&key) {
            built.push((key.0, key.1, packages.to_vec()));
            return result;
        }
        if let Some(result) = lock(&self.scripted).get(&key) {
            built.push((key.0, key.1, packages.to_vec()));
            return result.clone();
        }
        let seen = built.iter().any(|(t, p, _)| *t == key.0 && *p == key.1);
        built.push((key.0, key.1, packages.to_vec()));
        if seen {
            BuildResult::Current
        } else {
            BuildResult::Built {
                usage: Usage::default(),
                units: Vec::new(),
            }
        }
    }
}
