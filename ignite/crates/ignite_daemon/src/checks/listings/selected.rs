//! Gate and named tests can list a subset without publishing it as a family inventory.
//! Only the current daemon may reuse a partial listing. Its key includes both
//! the ordinary listing inputs and the selected paths and contents or test groups.
use super::super::{OpenTree, RunOptions, scope::GateChanges};
use super::{
    Arc, BTreeMap, BTreeSet, Checks, Family, HashMap, InputHash, Kept, ListingKey, PoisonError, fs,
    hash, inputs, remember,
};
use crate::server::Context;
use std::path::Path;

#[derive(Default)]
pub(in crate::checks) struct GatePaths(BTreeMap<String, (String, InputHash)>);

impl Checks {
    /// Chooses the families of `among` that the gate lists only for the files the change edits.
    /// A family the run does not list whole (see `left_whole.rs`) is always one of them: the
    /// causes that otherwise ask for its whole listing cost a landing up to 32 minutes.
    pub(in crate::checks) fn select_gate_paths(
        &self,
        ctx: &Context,
        tree: &mut OpenTree,
        among: &mut Vec<(&str, &Family)>,
        changes: &GateChanges<'_>,
        required: &BTreeSet<&str>,
        options: &RunOptions,
    ) {
        tree.gate_paths.clear();
        let narrow = ctx.config.gate.zero_extra_builds;
        let never_whole: BTreeSet<&str> = among
            .iter()
            .filter(|(name, family)| self.leaves_whole(ctx, name, family, options))
            .map(|(name, _)| *name)
            .collect();
        if narrow || !never_whole.is_empty() {
            tree.gate_paths
                .select(among, changes, required, &tree.path, narrow, &never_whole);
        }
    }
}

impl GatePaths {
    pub(in crate::checks) fn clear(&mut self) {
        self.0.clear();
    }

    pub(in crate::checks) fn get(&self, name: &str) -> Option<&String> {
        self.0.get(name).map(|(paths, _)| paths)
    }

    fn select(
        &mut self,
        among: &mut Vec<(&str, &Family)>,
        changes: &GateChanges<'_>,
        required: &BTreeSet<&str>,
        root: &Path,
        narrow: bool,
        never_whole: &BTreeSet<&str>,
    ) {
        among.retain(|&(name, family)| {
            let whole = !narrow || required.contains(name) || changes.need_listing(name, family);
            let never_whole = never_whole.contains(name);
            if family.gate_list_paths.is_empty() || whole && !never_whole {
                return true;
            }
            let matches = |path: &str| {
                family
                    .gate_list_paths
                    .iter()
                    .any(|pattern| inputs::path_matches(pattern, path))
            };
            // A deleted file cannot generate its old checks. Leave the original
            // inventory available to the deletion and regression checks. A family that is
            // never listed whole here lists the files that are left.
            let deletes = changes.deleted.iter().any(|path| matches(path));
            if deletes && !never_whole {
                return true;
            }
            let paths: BTreeSet<_> = changes
                .paths
                .iter()
                .map(String::as_str)
                .filter(|path| matches(path))
                .filter(|path| !changes.deleted.iter().any(|gone| gone == path))
                .collect();
            if paths.is_empty() {
                // A family kept here with no path is listed for the checks the gate names, or
                // else reported as left to tip verification.
                return whole || deletes || family.always_for(changes.paths);
            }
            let Ok(json) = serde_json::to_string(&paths) else {
                return true;
            };
            // Large changes and unreadable paths use normal full discovery, or leave a family
            // that is never listed whole here to tip verification.
            if json.len() > 16_384 {
                return true;
            }
            let Some(contents) = hash::listing_contents(&paths, |path| {
                let file = root.join(path);
                if !fs::symlink_metadata(&file).ok()?.is_file() {
                    return None;
                }
                fs::read(file).ok()
            }) else {
                return true;
            };
            self.0.insert(name.to_owned(), (json, contents));
            true
        });
    }

    pub(in crate::checks) fn key(&self, hashes: &mut HashMap<String, InputHash>) {
        for (name, (paths, contents)) in &self.0 {
            if let Some(base) = hashes.get_mut(name) {
                *base =
                    hash::listing_key(base, "partial gate discovery", paths, Some(contents), None);
            }
        }
    }
}

impl Checks {
    pub(in crate::checks) fn keep_partial(&self, key: ListingKey, kept: Kept) {
        let mut memory = self.listings.lock().unwrap_or_else(PoisonError::into_inner);
        remember(&mut memory, key, Arc::new(kept));
    }
}

/// The cheap index must include every first path component, including groups
/// that the adapter cannot list separately. A stale listing cannot tell us
/// whether a new group shares a prefix with the one the author named.
#[derive(serde::Deserialize)]
struct Groups {
    groups: Vec<String>,
    reserved: Vec<String>,
}

impl Groups {
    fn select(self, requested: &[String]) -> Option<Vec<String>> {
        let mut wanted = BTreeSet::new();
        for word in requested {
            let group = word.trim_end_matches('/');
            let matches = |candidate: &String| {
                candidate == group || (!word.ends_with('/') && candidate.starts_with(group))
            };
            if self.reserved.iter().any(matches) {
                return None;
            }
            let mut found = self.groups.iter().filter(|g| matches(g));
            if found.next()? != group || found.next().is_some() {
                return None;
            }
            wanted.insert(group);
        }
        // Preserve the full listing's order even if the author reversed the names.
        Some(
            self.groups
                .into_iter()
                .filter(|g| wanted.contains(g.as_str()))
                .collect(),
        )
    }
}

pub(super) struct Selection<'a> {
    requested: &'a [String],
    pub key: ListingKey,
}

impl<'a> Selection<'a> {
    pub fn new(
        family: &Family,
        scope: Option<&'a [String]>,
        key: Option<&ListingKey>,
    ) -> Option<Self> {
        let requested = scope.filter(|s| !s.is_empty() && !family.list_groups.is_empty())?;
        let mut key = key?.clone();
        let settings = serde_json::to_string(&(&family.list_groups, requested)).ok()?;
        key.hash = hash::listing_key(&key.hash, "partial test discovery", &settings, None, None);
        Some(Self { requested, key })
    }

    pub fn cached(&self, checks: &Checks) -> Option<(ListingKey, Arc<Kept>)> {
        let memory = checks
            .listings
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        Some((self.key.clone(), Arc::clone(memory.get(&self.key)?)))
    }

    /// A failed index command or ambiguous prefix leaves the ordinary list
    /// command in charge of matching names and reporting errors.
    pub fn resolve(
        &self,
        checks: &Checks,
        ctx: &Context,
        tree: &OpenTree,
        family: &Family,
        options: &super::RunOptions,
        time: &mut super::ListingTime,
    ) -> Option<Vec<String>> {
        let (result, span) = checks.launch(
            ctx,
            tree,
            &self.key.family,
            family,
            super::execute::LIST,
            family.list_groups.clone(),
            &tree.path,
            super::base_env(ctx),
            options,
        );
        time.add_try(&result, span, ctx.clock.now().millis());
        if result.exit != Some(0) {
            return None;
        }
        let groups: Groups = serde_json::from_slice(&fs::read(result.output).ok()?).ok()?;
        groups.select(self.requested)
    }
}

impl Checks {
    /// The packages to list a family for when `ignite test` named only checks of `matched`, as
    /// its newest listing has them: those packages, and every package of their workspaces
    /// that holds a path of `changed`, the files the tree's branch changes, so that a test the
    /// branch added to a package is listed too.
    pub(crate) fn test_scope(
        tree: &OpenTree,
        matched: &BTreeSet<String>,
        changed: &[String],
    ) -> Vec<String> {
        let packages = &tree.graph.packages;
        let workspaces: BTreeSet<&str> = packages
            .iter()
            .filter(|p| matched.contains(&p.name))
            .map(|p| p.workspace.as_str())
            .collect();
        let mut scope = matched.clone();
        for package in packages {
            let holds = changed.iter().any(|path| super::within(path, &package.dir));
            if holds && workspaces.contains(package.workspace.as_str()) {
                scope.insert(package.name.clone());
            }
        }
        scope.into_iter().collect()
    }
}
