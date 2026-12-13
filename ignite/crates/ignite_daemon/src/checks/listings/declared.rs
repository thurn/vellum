//! A listing may depend on a smaller inventory than the checks it names.
//! Hash each matched file once, including its path and exact working-tree bytes.

use super::{BTreeMap, BTreeSet, Checks, Family, InputHash, OpenTree, fs, hash, inputs};

pub(in crate::checks) struct Declared {
    settings: String,
    files: BTreeMap<String, InputHash>,
}

impl Declared {
    /// Whole listings use a single group. For per-package comparisons only a file inside
    /// a selected package belongs to that package alone. All other inputs affect every one.
    pub(in crate::checks) fn read(
        checks: &Checks,
        tree: &OpenTree,
        family: &Family,
        packages: &[String],
    ) -> Option<Self> {
        let mut groups: BTreeMap<String, BTreeSet<&str>> = BTreeMap::new();
        for path in &tree.tracked {
            if !family
                .list_inputs
                .iter()
                .any(|pattern| inputs::path_matches(pattern, path))
            {
                continue;
            }
            let mut owner = String::new();
            if !packages.is_empty()
                && let inputs::Area::Package(package) = inputs::area(path, &tree.graph)
                && packages.contains(&package)
            {
                owner = package;
            }
            groups.entry(owner).or_default().insert(path);
        }
        if groups.is_empty() {
            return None;
        }
        let mut files = BTreeMap::new();
        for (owner, paths) in groups {
            let hash = hash::listing_contents(&paths, |path| {
                let file = tree.path.join(path);
                if !fs::symlink_metadata(&file).ok()?.is_file() {
                    return None;
                }
                fs::read(file).ok()
            })?;
            files.insert(owner, hash);
        }
        let products: Vec<_> = family
            .list_needs
            .as_ref()
            .unwrap_or(&family.needs)
            .iter()
            .map(|name| checks.settings.manifest.products.get(name))
            .collect();
        let settings = serde_json::to_string(&(family, products)).ok()?;
        Some(Self { settings, files })
    }

    /// Keep the original toolchain, platform, commands and any observed package reads.
    pub(in crate::checks) fn key(&self, base: &InputHash, package: &str) -> InputHash {
        let own = if package.is_empty() {
            None
        } else {
            self.files.get(package)
        };
        hash::listing_key(base, &self.settings, package, self.files.get(""), own)
    }
}
