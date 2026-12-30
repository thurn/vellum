//! Read workspace members and their test targets from Cargo metadata.

use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

use super::{CrateGraph, InputError, Package, cfg, input_error, is_within, outermost, relative};

/// The name in [`TestTargets`] of a package's library unit-test binary.
pub const LIBRARY: &str = "";

/// Cargo test binaries, by integration test name or [`LIBRARY`], and their crate roots relative
/// to the checkout.
pub type TestTargets = BTreeMap<String, String>;

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<MetadataPackage>,
    workspace_root: String,
}

#[derive(Deserialize)]
struct MetadataPackage {
    name: String,
    manifest_path: String,
    dependencies: Vec<MetadataDependency>,
    #[serde(default)]
    targets: Vec<MetadataTarget>,
}

#[derive(Deserialize)]
struct MetadataTarget {
    src_path: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    kind: Vec<String>,
    #[serde(default, rename = "required-features")]
    required_features: Vec<String>,
    /// Whether `cargo test` runs the target as a test.
    #[serde(default = "tested")]
    test: bool,
}

const fn tested() -> bool {
    true
}

#[derive(Deserialize)]
pub(super) struct MetadataDependency {
    /// Set only for a path dependency, which is how a workspace package depends on another.
    pub(super) path: Option<String>,
    /// `None` for normal dependencies, `"build"` for build-dependencies, `"dev"` for
    /// dev-dependencies.
    #[serde(default)]
    kind: Option<String>,
    /// The platform or `cfg(..)` it is limited to.
    #[serde(default)]
    pub(super) target: Option<String>,
}

impl CrateGraph {
    /// Adds the packages of one workspace from the JSON of
    /// `cargo metadata --format-version 1 --no-deps`. `checkout` is the checkout's absolute
    /// root, which the paths in the JSON are made relative to.
    pub fn add_workspace(&mut self, metadata: &str, checkout: &str) -> Result<(), InputError> {
        self.add_workspace_at(metadata, checkout, None)
    }

    /// [`CrateGraph::add_workspace`] for a workspace whose lock file is in `home`, a directory
    /// relative to the checkout's root, which becomes each package's [`Package::workspace`].
    /// With `None`, the workspace's root manifest's directory is used.
    pub fn add_workspace_at(
        &mut self,
        metadata: &str,
        checkout: &str,
        home: Option<&str>,
    ) -> Result<(), InputError> {
        let parsed: Metadata = serde_json::from_str(metadata)
            .map_err(|e| input_error("cargo metadata", e.to_string()))?;
        let root = relative(&parsed.workspace_root, checkout)?;
        let workspace = home.map_or_else(|| root.clone(), |home| home.replace('\\', "/"));
        for package in &parsed.packages {
            let manifest = relative(&package.manifest_path, checkout)?;
            let dir = manifest
                .rsplit_once('/')
                .map_or(String::new(), |(dir, _)| dir.to_owned());
            let mut dep_dirs: Vec<String> = package
                .dependencies
                .iter()
                .filter_map(|d| relative(d.path.as_deref()?, checkout).ok())
                .collect();
            dep_dirs.sort();
            dep_dirs.dedup();
            let mut runtime_dep_dirs: Vec<String> = package
                .dependencies
                .iter()
                .filter(|d| d.kind.as_deref() != Some("dev"))
                .filter_map(|d| relative(d.path.as_deref()?, checkout).ok())
                .collect();
            runtime_dep_dirs.sort();
            runtime_dep_dirs.dedup();
            let target_dirs: BTreeSet<String> = package
                .targets
                .iter()
                .filter_map(|t| relative(&t.src_path, checkout).ok())
                .map(|src| {
                    src.rsplit_once('/')
                        .map_or(src.as_str(), |(d, _)| d)
                        .to_owned()
                })
                .filter(|target_dir| !target_dir.is_empty() && !is_within(target_dir, &dir))
                .collect();
            self.left_out
                .extend(cfg::left_out(&dir, &package.dependencies, checkout));
            if !package.targets.is_empty() && package.targets.iter().all(|t| !t.test) {
                self.untested.insert(package.name.clone());
            }
            if let Some(tests) = package.test_binaries(checkout) {
                self.test_binaries.insert(dir.clone(), tests);
            }
            self.packages.push(Package {
                name: package.name.clone(),
                dir,
                target_dirs: outermost(target_dirs),
                dep_dirs,
                runtime_dep_dirs,
                workspace: workspace.clone(),
                root: root.clone(),
            });
        }
        Ok(())
    }
}

impl MetadataPackage {
    /// The package's test binaries by integration target name, and the library's unit-test
    /// binary under [`LIBRARY`]. A target behind `required-features` has an empty source: Cargo
    /// skips it under `--tests` when the feature is off but refuses to build it when named.
    /// `None` when the package has tested binaries or examples, whose tests no name here covers.
    fn test_binaries(&self, checkout: &str) -> Option<TestTargets> {
        const LIBRARIES: [&str; 6] = ["lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"];
        let mut tests = TestTargets::new();
        for target in self.targets.iter().filter(|t| t.test) {
            let library = target.kind.iter().all(|k| LIBRARIES.contains(&k.as_str()));
            let name = if library {
                LIBRARY
            } else if target.kind == ["test"]
                && !target.name.is_empty()
                && target
                    .name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
            {
                &target.name
            } else {
                return None;
            };
            let source = if target.required_features.is_empty() {
                relative(&target.src_path, checkout).ok()?
            } else {
                String::new()
            };
            if tests.insert(name.to_owned(), source).is_some() {
                return None;
            }
        }
        (!tests.is_empty()).then_some(tests)
    }
}

impl CrateGraph {
    /// Only a single package with this name can identify the test sources.
    pub fn test_targets(&self, name: &str) -> Option<&TestTargets> {
        let mut matches = self.packages.iter().filter(|p| p.name == name);
        let package = matches.next()?;
        if matches.next().is_some() {
            return None;
        }
        self.test_binaries.get(&package.dir)
    }
}
