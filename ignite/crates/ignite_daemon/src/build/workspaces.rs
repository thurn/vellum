//! Selects the Cargo workspaces whose metadata the checks or a product need.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

use ignite_core::inputs::{CrateGraph, is_within};
use ignite_core::manifest::{Adapter, Family, InputPattern, Manifest, Product};
use ignite_core::traits::{Error, Result};

use super::file_name;

/// Clues to which workspaces a command uses, before Cargo has described their packages.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct CargoScope {
    all: bool,
    dirs: BTreeSet<String>,
    paths: BTreeSet<String>,
    packages: BTreeSet<String>,
}

impl CargoScope {
    pub(crate) fn all() -> Self {
        Self {
            all: true,
            ..Self::default()
        }
    }

    /// The workspaces that `dirs` lie in.
    pub(crate) fn directories<'a>(dirs: impl Iterator<Item = &'a str>) -> Self {
        let mut scope = Self::default();
        for dir in dirs {
            scope.directory(dir);
        }
        scope
    }

    pub(crate) fn product(product: &Product, packages: &[String]) -> Self {
        let mut scope = Self::default();
        scope.directory(product.dir.as_deref().unwrap_or(""));
        if product.dir.is_none()
            && product
                .build
                .split_whitespace()
                .any(|arg| arg == super::PACKAGES)
        {
            scope.packages.extend(packages.iter().cloned());
        }
        for pattern in &product.inputs {
            scope.input(pattern);
        }
        scope
    }

    /// A listing's crate closure uses its declared paths and the directories of its products
    /// to identify the workspaces it lists.
    pub(crate) fn include_family(
        &mut self,
        manifest: &Manifest,
        family: &Family,
        patterns: &[InputPattern],
    ) {
        let has_closure = patterns.contains(&InputPattern::CrateClosure);
        let dirs = family
            .needs
            .iter()
            .chain(family.list_needs.iter().flatten())
            .filter_map(|name| manifest.products.get(name)?.dir.as_deref());
        let mut has_directory = false;
        for dir in dirs {
            self.directory(dir);
            if has_closure {
                self.closure_path(dir);
            }
            has_directory = true;
        }
        if family.adapter == Adapter::Nextest {
            let dir = family
                .needs
                .first()
                .and_then(|name| manifest.products.get(name))
                .and_then(|product| product.dir.as_deref());
            self.directory(dir.unwrap_or(""));
        }

        for pattern in patterns {
            self.input(pattern);
            if has_closure && let InputPattern::Path(path) = pattern {
                self.closure_path(path);
            }
        }
        if has_closure
            && !has_directory
            && patterns.iter().all(|p| *p == InputPattern::CrateClosure)
        {
            self.all = true;
        }
    }

    pub(crate) fn require_packages(&mut self, packages: impl Iterator<Item = String>) {
        self.packages.extend(packages);
    }

    fn directory(&mut self, dir: &str) {
        if !dir.is_empty()
            && !Path::new(dir)
                .components()
                .all(|part| matches!(part, std::path::Component::Normal(_)))
        {
            self.all = true;
        } else {
            self.dirs.insert(dir.trim_end_matches('/').to_owned());
        }
    }

    fn input(&mut self, pattern: &InputPattern) {
        match pattern {
            InputPattern::Crate(name)
            | InputPattern::CrateLib(name)
            | InputPattern::CrateBuild(name) => {
                self.packages.insert(name.clone());
            }
            InputPattern::Path(path)
                if matches!(
                    file_name(path),
                    "Cargo.toml" | "Cargo.lock" | "rust-toolchain.toml" | "rust-toolchain"
                ) && !path.contains(['*', '?', '[']) =>
            {
                self.directory(path.rsplit_once('/').map_or("", |(dir, _)| dir));
            }
            _ => {}
        }
    }

    fn closure_path(&mut self, path: &str) {
        let prefix = literal_prefix(path);
        self.all |= prefix.is_empty();
        self.paths.insert(prefix);
    }
}

pub(crate) fn literal_prefix(path: &str) -> String {
    path.split('/')
        .take_while(|segment| !segment.contains(['*', '?', '[']))
        .collect::<Vec<_>>()
        .join("/")
}

/// The directory of each tracked lock file.
pub(super) fn homes(tracked: &[String]) -> Vec<&str> {
    tracked
        .iter()
        .filter(|path| file_name(path) == "Cargo.lock")
        .map(|lock| lock.rsplit_once('/').map_or("", |(dir, _)| dir))
        .collect()
}

/// The closest workspace lock at or above a directory.
pub(super) fn nearest<'a>(dir: &str, homes: &[&'a str]) -> Option<&'a str> {
    homes
        .iter()
        .copied()
        .filter(|home| is_within(dir, home))
        .max_by_key(|home| home.len())
}

/// Cargo finds a workspace from the directory of its lock file. A lock file without a
/// manifest beside it may use `resolver.lockfile-path`, so its home cannot be inferred
/// from its position in the checkout. Always read it.
pub(super) fn read(
    checkout: &Path,
    tracked: &[String],
    scope: &CargoScope,
    mut cargo: impl FnMut() -> Command,
) -> Result<CrateGraph> {
    let homes = homes(tracked);
    let mut wanted = BTreeSet::new();
    for dir in &scope.dirs {
        wanted.extend(nearest(dir, &homes));
    }
    for &home in &homes {
        if !checkout.join(home).join("Cargo.toml").is_file()
            || scope
                .paths
                .iter()
                .any(|path| is_within(path, home) || is_within(home, path))
        {
            wanted.insert(home);
        }
    }
    if scope.all || wanted.is_empty() || scope.dirs.iter().any(|dir| nearest(dir, &homes).is_none())
    {
        wanted.extend(homes.iter().copied());
    }

    // Cargo reports canonical paths, including for a checkout opened through a symlink.
    let real = ignite_os::paths::canonicalize(checkout).unwrap_or_else(|_| checkout.to_owned());
    let root = real.to_string_lossy();
    let mut loaded = BTreeMap::new();
    loop {
        for home in std::mem::take(&mut wanted) {
            let dir = checkout.join(home);
            let output = cargo()
                .args(["metadata", "--format-version", "1", "--no-deps"])
                .current_dir(&dir)
                .output()?;
            if !output.status.success() {
                return Err(Error::Io(format!(
                    "cargo metadata in {} failed: {}",
                    dir.display(),
                    String::from_utf8_lossy(&output.stderr).trim()
                )));
            }
            let mut graph = CrateGraph::default();
            graph
                .add_workspace_at(&String::from_utf8_lossy(&output.stdout), &root, Some(home))
                .map_err(|e| Error::Invalid(e.to_string()))?;
            // A path dependency may belong to a different workspace.
            wanted.extend(graph.packages.iter().flat_map(|package| {
                package
                    .dep_dirs
                    .iter()
                    .filter_map(|dep| nearest(dep, &homes))
            }));
            loaded.insert(home, graph);
        }
        if scope.packages.iter().any(|name| {
            !loaded
                .values()
                .any(|graph| graph.packages.iter().any(|p| p.name == *name))
        }) {
            // A named package outside the inferred workspaces may be a new or moved package.
            wanted.extend(homes.iter().copied());
        }
        wanted.retain(|home| !loaded.contains_key(home));
        if wanted.is_empty() {
            break;
        }
    }
    let mut graph = CrateGraph::default();
    for (_, mut workspace) in loaded {
        graph.packages.append(&mut workspace.packages);
        graph.left_out.append(&mut workspace.left_out);
        graph.test_binaries.append(&mut workspace.test_binaries);
    }
    Ok(graph)
}
