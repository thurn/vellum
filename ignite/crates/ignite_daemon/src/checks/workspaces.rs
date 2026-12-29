//! Opens a check tree and reads the Cargo metadata needed to scope and key its checks.

use std::borrow::Cow;
use std::collections::HashSet;

use ignite_core::ids::TreeId;
use ignite_core::inputs::CrateGraph;
use ignite_core::manifest::InputPattern;
use ignite_core::protocol::hub::RunStage;
use ignite_core::traits::{Error, Result};

use super::listings::{self, Listing};
use super::{Checks, OpenTree};
use crate::build::CargoScope;
use crate::server::Context;

impl Checks {
    /// Opens `tree` for one command, with this runner as it runs there: a view whose families
    /// and products are those of the tree's own manifests, in `repository.checks` within it.
    /// Every command on the tree goes through the view, so the commands it lists, builds and
    /// runs are the tree's, whatever manifests this runner was made with; those stand only for
    /// a tree with no manifest directory. Manifests the tree has but that cannot be parsed are
    /// an error.
    ///
    /// Which of those families this machine runs also comes from the tree: from the
    /// `[machine.<hostname>]` table of the tree's `ignite.toml`, when it has one. The runner's
    /// own list was read from the main checkout when the daemon started, and the main checkout
    /// follows `master`. A change that adds a family to this machine's list, made because tip
    /// verification found no machine to run that family, could then never take effect: `master`
    /// waits for the family, and the daemon waits for `master`. A tree whose `ignite.toml` does
    /// not parse keeps the runner's own list.
    pub(crate) fn open(&self, ctx: &Context, tree: &TreeId) -> Result<(Checks, OpenTree)> {
        self.open_for(ctx, tree, RunStage::TipBefore)
    }

    pub(super) fn open_for(
        &self,
        ctx: &Context,
        tree: &TreeId,
        stage: RunStage,
    ) -> Result<(Checks, OpenTree)> {
        self.open_scoped(ctx, tree, stage, None)
    }

    /// The compiler that the checkout at `path` selects (see `TreeSource::toolchain`).
    pub(crate) fn compiler_of(&self, path: &std::path::Path) -> Result<Option<String>> {
        self.trees.toolchain(path)
    }

    pub(crate) fn open_scoped(
        &self,
        ctx: &Context,
        tree: &TreeId,
        stage: RunStage,
        only: Option<&HashSet<&str>>,
    ) -> Result<(Checks, OpenTree)> {
        let _reading = crate::steps::during("reading the check manifests and Cargo metadata");
        let (checks, path) = self.open_settings(ctx, tree, stage)?;
        let tracked = self.trees.tracked(&path)?;
        let scope = checks.cargo_scope(ctx, only);
        let graph = self.trees.crate_graph(&path, &tracked, &scope)?;
        let tree = OpenTree {
            halt: None,
            next_packages: Vec::new(),
            comparison_tests: std::collections::BTreeMap::new(),
            pending: None,
            train: None,
            id: tree.clone(),
            path,
            tracked,
            graph,
            gate_paths: listings::GatePaths::default(),
            signals: listings::Signals::new(stage),
            list_until: None,
            files: std::sync::OnceLock::new(),
            gate_changes: None,
        };
        Ok((checks, tree))
    }

    /// Reads the checkout's settings without scanning its files or asking Cargo for a graph.
    /// Publishing a verdict after the gate only needs the current manifest and changed paths.
    pub(crate) fn open_settings(
        &self,
        ctx: &Context,
        tree: &TreeId,
        stage: RunStage,
    ) -> Result<(Checks, std::path::PathBuf)> {
        let path = self
            .trees
            .path(tree)
            .ok_or_else(|| Error::NotFound(format!("tree {tree}")))?;
        let own = crate::manifests::in_tree(&path, &ctx.config.repository.checks)
            .map_err(|e| Error::Invalid(format!("the manifests of tree {tree}: {e}")))?;
        let mut settings = self.settings.clone();
        // Updating the main checkout during a train used to change every check key even
        // though the train still built with the compiler pinned in its own checkout.
        if let Some(version) = self.trees.toolchain(&path)? {
            settings.toolchain = version;
        }
        // Trees with different compilers would share every key.
        if settings.toolchain.is_empty() {
            return Err(Error::Invalid(format!("no compiler is known for {tree}")));
        }
        if let Some(own) = own {
            settings.declared = own.families.keys().cloned().collect();
            settings.manifest = own;
        }
        settings.manifest.select_stage(&ctx.config, stage);
        self.apply_machine_table(ctx, &path, tree, &mut settings);
        Ok((self.with_settings(settings), path))
    }

    /// Read the workspaces the candidate families declare. An open-ended crate closure
    /// keeps the whole graph. A check that prints further crate inputs can still ask for
    /// the full graph when its listing is keyed.
    pub(super) fn cargo_scope(&self, ctx: &Context, only: Option<&HashSet<&str>>) -> CargoScope {
        let mut scope = CargoScope::default();
        let manifest = &self.settings.manifest;
        for (name, declared) in &manifest.families {
            if only.is_some_and(|only| !only.contains(name.as_str())) {
                continue;
            }
            let family = &declared.family;
            let mut patterns = self.scope_patterns(ctx, family);
            patterns.extend(family.check_inputs.iter().cloned().map(InputPattern::from));
            scope.include_family(manifest, family, &patterns);
        }
        scope
    }

    /// A JSONL listing can supply crate inputs its manifest did not declare. Use the
    /// conservative graph if it names a package outside the workspaces read so far.
    pub(super) fn listed_crate_graph<'a>(
        &self,
        tree: &'a OpenTree,
        listing: &Listing,
    ) -> Result<Cow<'a, CrateGraph>> {
        let known: HashSet<_> = tree
            .graph
            .packages
            .iter()
            .map(|p| p.name.as_str())
            .collect();
        let mut seen_inputs = HashSet::new();
        for check in &listing.checks {
            let unknown_package = check
                .package
                .as_deref()
                .is_some_and(|package| !known.contains(package));
            let unknown_input = seen_inputs.insert((check.inputs.as_ptr(), check.inputs.len()))
                && check.inputs.iter().any(|input| {
                    input
                        .strip_prefix("crate:")
                        .or_else(|| input.strip_prefix("crate-lib:"))
                        .or_else(|| input.strip_prefix("crate-build:"))
                        .is_some_and(|name| !known.contains(name))
                });
            if unknown_package || unknown_input {
                return self
                    .trees
                    .crate_graph(&tree.path, &tree.tracked, &CargoScope::all())
                    .map(Cow::Owned);
            }
        }
        Ok(Cow::Borrowed(&tree.graph))
    }
}
