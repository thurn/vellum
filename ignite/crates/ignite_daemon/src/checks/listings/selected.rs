//! The gate can list an edited subset without publishing it as a family inventory.
//! Only the current daemon may reuse a partial listing. Its key includes both
//! the ordinary listing inputs and the sorted selected paths and contents.
use super::super::{OpenTree, scope::GateChanges};
use super::{
    Arc, BTreeMap, BTreeSet, Checks, Family, HashMap, InputHash, Kept, ListingKey, PoisonError, fs,
    hash, inputs, remember,
};
use crate::server::Context;
use std::path::Path;

#[derive(Default)]
pub(in crate::checks) struct GatePaths(BTreeMap<String, (String, InputHash)>);

impl OpenTree {
    pub(in crate::checks) fn select_gate_paths(
        &mut self,
        ctx: &Context,
        among: &mut Vec<(&str, &Family)>,
        changes: &GateChanges<'_>,
        required: &BTreeSet<&str>,
    ) {
        self.gate_paths.clear();
        if ctx.config.gate.zero_extra_builds {
            self.gate_paths.select(among, changes, required, &self.path);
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
    ) {
        among.retain(|&(name, family)| {
            if family.gate_list_paths.is_empty()
                || required.contains(name)
                || changes.deleted_input_families.contains(name)
                || !family.digest_gate_patterns(changes.paths).is_empty()
            {
                return true;
            }
            let matches = |path: &str| {
                family
                    .gate_list_paths
                    .iter()
                    .any(|pattern| inputs::path_matches(pattern, path))
            };
            // A deleted file cannot generate its old checks. Leave the original
            // inventory available to the deletion and regression checks.
            if changes.deleted.iter().any(|path| matches(path)) {
                return true;
            }
            let paths: BTreeSet<_> = changes
                .paths
                .iter()
                .map(String::as_str)
                .filter(|path| matches(path))
                .collect();
            if paths.is_empty() {
                return family.always_for(changes.paths);
            }
            let Ok(json) = serde_json::to_string(&paths) else {
                return true;
            };
            // Large changes and unreadable paths use normal full discovery.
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
