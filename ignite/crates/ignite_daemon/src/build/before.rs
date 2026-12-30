//! A step that runs in a tree before each build of a product that compiles, ahead of the wait
//! for the tree's seed. A cloud session uses it to replace the tree's Cargo target directories
//! with a nearer build pack from the hub's mirror (`crate::cloud_trees::Repack`).

use ignite_core::ids::TreeId;
use ignite_core::traits::BuildResult;

use super::BuildManager;

/// What a cloud session does around the builds that compile.
pub trait CompileStep: Send + Sync {
    /// Runs before a build in `tree` whose compiled crates go to `target`
    /// ([`Product::reused_output`]). It returns once the tree may build.
    ///
    /// [`Product::reused_output`]: ignite_core::manifest::Product::reused_output
    fn before(&self, tree: &TreeId, target: &str);

    /// Runs after a build in `tree` whose compiled crates go to `target` succeeded, or found the
    /// tree already held the product.
    fn built(&self, tree: &TreeId, target: &str);
}

impl BuildManager {
    /// Runs `step` around each build of a product that compiles ([`Product::uses_build_slot`]).
    /// Only the first step given is kept.
    ///
    /// [`Product::uses_build_slot`]: ignite_core::manifest::Product::uses_build_slot
    pub fn before_compiling(&self, step: Box<dyn CompileStep>) {
        let _ = self.before_compiling.set(step);
    }

    pub(super) fn run_before_compiling(&self, tree: &TreeId, product: &str) {
        let Some(step) = self.before_compiling.get() else {
            return;
        };
        if let Some(target) = self.compiled_target(tree, product) {
            step.before(tree, &target);
        }
    }

    pub(super) fn run_after_compiling(&self, tree: &TreeId, product: &str, result: &BuildResult) {
        let Some(step) = self.before_compiling.get() else {
            return;
        };
        if !matches!(result, BuildResult::Failed { .. })
            && let Some(target) = self.compiled_target(tree, product)
        {
            step.built(tree, &target);
        }
    }

    /// The directory the compiled crates of `product` go to, if its build compiles.
    fn compiled_target(&self, tree: &TreeId, product: &str) -> Option<String> {
        let manifest = self.manifest(tree).ok()?;
        let product = manifest.products.get(product)?;
        product
            .uses_build_slot()
            .then(|| product.reused_output().map(str::to_owned))?
    }
}
