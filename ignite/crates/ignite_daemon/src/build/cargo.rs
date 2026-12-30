//! Cargo's package arguments for a build, and the comparison of a subset's features with the
//! whole workspace's (see the parent module's documentation).
//!
//! A product's packages are those of its directory ([`CrateGraph::dir_packages`]): the
//! workspace whose lock file is there, or, in a workspace that holds packages under several
//! products' directories, the packages under the product's own. A build of the whole directory
//! then runs Cargo with `--workspace` and an `--exclude` for each package of the workspace
//! outside the directory, so it never compiles another directory's packages.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use ignite_core::ids::{InputHash, TreeId};
use ignite_core::inputs::{self, CrateGraph, TestTargets};
use ignite_core::manifest::{InputPattern, Product, ProgramScope};
use ignite_core::protocol::hub::CompileUnit;
use ignite_core::traits::{Error, Result};

use super::{BuildManager, CARGO_FILES, PACKAGES, Plan, Request, coverage, file_name, hash_of};

/// Cargo walks up from its working directory. A sibling workspace's
/// toolchain or local configuration must not expire this product.
pub(super) fn settings(path: &str) -> bool {
    setting_root(path).is_some()
}

fn setting_root(path: &str) -> Option<&std::path::Path> {
    let parent = std::path::Path::new(path).parent()?;
    match super::file_name(path) {
        "rust-toolchain" | "rust-toolchain.toml" => Some(parent),
        "config" | "config.toml" if parent.ends_with(".cargo") => parent.parent(),
        _ => None,
    }
}

/// Tracked Cargo inputs that can change resolution for a package selection.
pub(crate) fn resolution_files(tracked: &[String]) -> Vec<String> {
    tracked
        .iter()
        .filter(|path| CARGO_FILES.contains(&file_name(path)) || settings(path))
        .cloned()
        .collect()
}

/// Whether the build's Cargo feature comparison also applies to the listing.
/// The listing may set target and test filters while keeping Cargo's default features.
pub(crate) fn can_share_listing_packages(product: &Product, command: &str) -> bool {
    if !product.inputs.contains(&InputPattern::CrateClosure)
        || !super::coverage::test_build(&product.build)
        || !product
            .build
            .split_whitespace()
            .any(|word| word == PACKAGES)
    {
        return false;
    }
    let mut words = command.split_whitespace();
    if words.next() != Some("cargo")
        || words.next() != Some("nextest")
        || words.next() != Some("list")
    {
        return false;
    }
    while let Some(word) = words.next() {
        match word {
            "{packages}" | "--locked" | "--cargo-quiet" | "--tests" => {}
            "--message-format" | "--cargo-message-format" | "-E" => {
                if words.next().is_none() {
                    return false;
                }
            }
            _ => return false,
        }
    }
    true
}

/// Both products must resolve exactly the same inputs. The repository declares
/// that the larger command builds the same binaries as the smaller one.
fn supplies_programs(source: &Product, wanted: &Product) -> bool {
    source.program_scope == ProgramScope::Machine
        && wanted.program_scope == ProgramScope::Machine
        && source.dir == wanted.dir
        && source.inputs == wanted.inputs
        && source.compile_inputs == wanted.compile_inputs
        && source.exclude == wanted.exclude
        && source.outputs == wanted.outputs
        && source.programs.len() > wanted.programs.len()
        && wanted.programs.iter().all(|p| source.programs.contains(p))
}

/// The toolchain pin and repository Cargo configuration can change the artifacts
/// even if a product only declares the crate sources as inputs.
pub(super) fn product_hash(
    product: &Product,
    args: &[String],
    ids: &[(String, ignite_core::ids::Oid)],
    cargo_ids: &[(String, ignite_core::ids::Oid)],
) -> InputHash {
    let mut command = vec![args.join(" ")];
    if product.reuse_packages
        || product.program_scope == ProgramScope::Machine
        || args.first().is_some_and(|arg| arg == "cargo")
    {
        let dir = product.dir.as_deref().unwrap_or_default();
        let settings: Vec<_> = cargo_ids
            .iter()
            .filter(|(path, _)| {
                setting_root(path).is_some_and(|root| std::path::Path::new(dir).starts_with(root))
            })
            .cloned()
            .collect();
        command.push(super::hash_of(&settings, &product.outputs).to_string());
        command.push(dir.to_owned());
    }
    if product.program_scope == ProgramScope::Machine {
        command.extend(product.programs.iter().cloned());
    }
    super::hash_of(ids, &command)
}

/// The state of the Cargo files that can change how Cargo resolves a build in the product's
/// directory: every one of `cargo_ids` except those in a workspace that neither holds the
/// directory nor is reached from it by path dependencies.
///
/// It once covered every Cargo file of the repository. A commit that added a dependency to an
/// unrelated workspace then expired the packages a tree had built, and the next landing pass
/// asked Cargo for them again and compared their features again.
fn product_state(
    product: &Product,
    graph: &CrateGraph,
    tracked: &[String],
    cargo_ids: &[(String, ignite_core::ids::Oid)],
) -> InputHash {
    let every = || hash_of(cargo_ids, &[]);
    let homes = super::workspaces::homes(tracked);
    let Some(home) = product
        .dir
        .as_deref()
        .and_then(|dir| super::workspaces::nearest(dir, &homes))
    else {
        return every();
    };
    let mut reached = BTreeSet::from([home]);
    let mut queue = vec![home];
    while let Some(home) = queue.pop() {
        let mut members = graph
            .packages
            .iter()
            .filter(|package| package.workspace == home)
            .peekable();
        // A workspace the graph does not describe could reach any other.
        if members.peek().is_none() {
            return every();
        }
        for dir in members.flat_map(|package| &package.dep_dirs) {
            if let Some(next) = super::workspaces::nearest(dir, &homes)
                && reached.insert(next)
            {
                queue.push(next);
            }
        }
    }
    let dir = std::path::Path::new(product.dir.as_deref().unwrap_or_default());
    let own: Vec<_> = cargo_ids
        .iter()
        .filter(|(path, _)| {
            let parent = path.rsplit_once('/').map_or("", |(parent, _)| parent);
            super::workspaces::nearest(parent, &homes).is_none_or(|home| reached.contains(home))
                || setting_root(path).is_some_and(|root| dir.starts_with(root))
        })
        .cloned()
        .collect();
    hash_of(&own, &[])
}

/// The packages of `packages` that a build in the product's directory can select: its
/// directory's packages. Cargo refuses `-p` for a package of another workspace, even one the
/// members depend on by path, and the whole build fails, and a package of the same workspace
/// outside the directory belongs to another product. A product with no directory, or one whose
/// directory holds no package, keeps every package asked for.
pub(super) fn members(product: &Product, packages: &[String], graph: &CrateGraph) -> Vec<String> {
    let Some(dir) = product.dir.as_deref() else {
        return packages.to_vec();
    };
    let selected = graph.dir_packages(dir).members;
    if selected.is_empty() {
        return packages.to_vec();
    }
    packages
        .iter()
        .filter(|name| selected.iter().any(|p| p.name == **name))
        .cloned()
        .collect()
}

/// The packages a build of the product's whole directory leaves out: each package of its
/// workspace outside the directory, then the product's own `exclude`. Only the product's
/// `exclude` when the directory is its workspace's home.
pub(crate) fn whole_exclude(product: &Product, graph: &CrateGraph) -> Vec<String> {
    let dir = product.dir.as_deref().unwrap_or("");
    let mut exclude = graph.dir_packages(dir).outside;
    for name in &product.exclude {
        if !exclude.contains(name) {
            exclude.push(name.clone());
        }
    }
    exclude
}

/// The product's input patterns with `crate-closure` replaced by a `crate:` pattern for each
/// package named, or for every package of the product's directory when none is.
pub(super) fn expand(
    product: &Product,
    packages: &[String],
    graph: &CrateGraph,
) -> Result<Vec<InputPattern>> {
    let scoped: BTreeSet<&str> = product
        .compile_inputs
        .values()
        .flatten()
        .map(String::as_str)
        .collect();
    let mut patterns = Vec::new();
    for pattern in &product.inputs {
        if *pattern != InputPattern::CrateClosure {
            if !matches!(pattern, InputPattern::Path(path) if scoped.contains(path.as_str())) {
                patterns.push(pattern.clone());
            }
            continue;
        }
        let names: Vec<String> = if packages.is_empty() {
            graph
                .dir_packages(product.dir.as_deref().unwrap_or(""))
                .members
                .into_iter()
                .filter(|p| !product.exclude.contains(&p.name))
                .map(|p| p.name.clone())
                .collect()
        } else {
            packages.to_vec()
        };
        if names.is_empty() {
            return Err(Error::Invalid(
                "crate-closure names no package: the request names none and the product's \
                 directory holds no workspace package"
                    .to_owned(),
            ));
        }
        if !product.compile_inputs.is_empty() {
            let mut external = BTreeSet::new();
            for name in &names {
                let closure = inputs::closure(name, graph)
                    .map_err(|error| Error::Invalid(error.to_string()))?;
                for dependency in closure {
                    external.extend(
                        product
                            .compile_inputs
                            .get(&dependency)
                            .into_iter()
                            .flatten(),
                    );
                }
            }
            patterns.extend(external.into_iter().cloned().map(InputPattern::Path));
        }
        patterns.extend(names.into_iter().map(InputPattern::Crate));
    }
    Ok(patterns)
}

/// The product's input patterns as a build that was asked for `packages` and compiled `units`
/// read them: `crate-closure` stands for the packages asked for, or the product's directory's
/// when none is, and for each package compiled, since the build manager may build the whole
/// workspace for a subset.
pub(crate) fn built_inputs(
    product: &Product,
    packages: &[String],
    units: &[CompileUnit],
    graph: &CrateGraph,
) -> Result<Vec<InputPattern>> {
    let mut names = if product.build.split_whitespace().any(|w| w == PACKAGES) {
        members(product, packages, graph)
    } else {
        Vec::new()
    };
    if names.is_empty() {
        let dir = product.dir.as_deref().unwrap_or("");
        names = graph
            .dir_packages(dir)
            .members
            .into_iter()
            .filter(|p| !product.exclude.contains(&p.name))
            .map(|p| p.name.clone())
            .collect();
    }
    let compiled = |name: &str| {
        let name = name.replace('-', "_");
        units
            .iter()
            .any(|unit| unit.mode != crate::wrap::RUN_MODE && unit.crate_name == name)
    };
    names.extend(
        graph
            .packages
            .iter()
            .filter(|p| compiled(&p.name))
            .map(|p| p.name.clone()),
    );
    names.retain(|name| graph.packages.iter().any(|p| &p.name == name));
    names.sort();
    names.dedup();
    expand(product, &names, graph)
}

/// What a whole-workspace feature tree depends on: the workspace's directory, the state of its
/// Cargo files and the packages the product leaves out of it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct WholeKey {
    pub(super) dir: String,
    pub(super) cargo_state: InputHash,
    pub(super) exclude: Vec<String>,
}

/// Cargo's arguments selecting `packages`, or the whole workspace less `exclude` when none are
/// named.
pub(super) fn package_args(packages: &[String], exclude: &[String]) -> Vec<String> {
    if packages.is_empty() {
        let mut args = vec!["--workspace".to_owned()];
        args.extend(
            exclude
                .iter()
                .flat_map(|p| ["--exclude".to_owned(), p.clone()]),
        );
        return args;
    }
    packages
        .iter()
        .flat_map(|p| ["-p".to_owned(), p.clone()])
        .collect()
}

/// The build command split at whitespace, with `{packages}` replaced by Cargo's package
/// arguments. The command runs directly, not through a shell.
pub(crate) fn command(build: &str, packages: &[String], exclude: &[String]) -> Vec<String> {
    build
        .split_whitespace()
        .flat_map(|word| {
            if word == PACKAGES {
                package_args(packages, exclude)
            } else {
                vec![word.to_owned()]
            }
        })
        .collect()
}

/// Select the same test binaries for Cargo's build and nextest's list and run.
pub(crate) fn select_tests(args: &mut Vec<String>, tests: &TestTargets) {
    if let Some(i) = args.iter().position(|word| word == "--tests") {
        args.splice(
            i..=i,
            tests
                .keys()
                .flat_map(|name| {
                    if name == inputs::LIBRARY {
                        vec!["--lib".to_owned()]
                    } else {
                        vec!["--test".to_owned(), name.clone()]
                    }
                }),
        );
    }
}

/// Each package in `cargo tree -e features --format '{p}|{f}'` output with the feature sets it
/// is built with, keyed by [`package_key`]. A package can appear with more than one set, for
/// example once as a build dependency and once as a normal one. Lines without `|` are feature
/// nodes and are skipped.
fn feature_sets(text: &str) -> BTreeMap<&str, BTreeSet<&str>> {
    let mut sets: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for line in text.lines() {
        let Some((package, features)) = line.split_once('|') else {
            continue;
        };
        let features = features.trim_end().trim_end_matches("(*)").trim_end();
        sets.entry(package_key(package.trim()))
            .or_default()
            .insert(features);
    }
    sets
}

/// A package of `cargo tree`'s `{p}` without the directory of a local package: `name v1.0.0
/// (/trees/tree-02/engine/crates/name)` becomes `name v1.0.0`, while a git source such as
/// `(https://github.com/o/r#c8d6e3ef)` stays. The whole workspace's feature tree is computed once
/// per state of the Cargo files and shared by every tree, and a local package's directory names
/// the tree it was computed in. With the directory kept, every workspace package of any other
/// tree compared as different, so each `ignite test` there built and listed the whole
/// workspace's test binaries rather than its tests' packages: after a one-line change to
/// `vellum_rules`, 45 crates and 72 to 143 CPU seconds where the package alone took 14.
fn package_key(package: &str) -> &str {
    let Some(start) = package.rfind(" (") else {
        return package;
    };
    let Some(source) = package[start + 2..].strip_suffix(')') else {
        return package;
    };
    let windows_drive = source.as_bytes().get(1) == Some(&b':');
    if source.starts_with('/') || source.starts_with('\\') || windows_drive {
        &package[..start]
    } else {
        package
    }
}

/// An incomplete tree can report no differences without proving that the
/// requested packages use the workspace's features.
#[derive(Clone, Default)]
pub(super) struct Comparison {
    pub(super) differing: Vec<String>,
    pub(super) complete: bool,
}

/// Compare each crate in the subset with the workspace and check that Cargo
/// reported every selected package before using this build for another selection.
pub(super) fn compare(whole: &str, subset: &str, packages: &[String]) -> Comparison {
    let whole = feature_sets(whole);
    let subset = feature_sets(subset);
    let names: BTreeSet<_> = subset
        .keys()
        .filter_map(|key| key.split_whitespace().next())
        .collect();
    let complete = packages.iter().all(|p| names.contains(p.as_str()));
    let mut differing: BTreeSet<String> = BTreeSet::new();
    for (package, sets) in subset {
        if whole.get(package) != Some(&sets) {
            let name = package.split_whitespace().next().unwrap_or(package);
            differing.insert(name.to_owned());
        }
    }
    Comparison {
        differing: differing.into_iter().collect(),
        complete,
    }
}

impl BuildManager {
    pub(super) fn plan(&self, tree: &TreeId, name: &str, packages: &[String]) -> Result<Plan> {
        self.plan_tests(tree, name, packages, None)
    }

    pub(super) fn plan_tests(
        &self,
        tree: &TreeId,
        name: &str,
        packages: &[String],
        tests: Option<&TestTargets>,
    ) -> Result<Plan> {
        let manifest = self.manifest(tree)?;
        let product = manifest
            .products
            .get(name)
            .ok_or_else(|| Error::NotFound(format!("no product named {name:?} is declared")))?
            .clone();
        let path = self
            .trees
            .path(tree)
            .ok_or_else(|| Error::NotFound(format!("no build tree {tree}")))?;
        // A command without `{packages}` builds the same thing whatever the caller needs, so
        // every request for it is one request, and there is no subset whose features to check.
        let tracked = self.trees.tracked(&path)?;
        let cargo_files = resolution_files(&tracked);
        let cargo_ids = inputs::object_ids(self.git.as_ref(), &path, &cargo_files)?;
        let cargo_state = hash_of(&cargo_ids, &[]);
        let mut scope = super::CargoScope::product(&product, packages);
        let mut graph = self.graph(&path, &tracked, &cargo_state, scope.clone())?;
        let mut packages = if product.build.split_whitespace().any(|w| w == PACKAGES) {
            members(&product, packages, &graph)
        } else {
            Vec::new()
        };
        if product.inputs.contains(&InputPattern::CrateClosure) {
            // A product whose directory holds no member keeps all the names the caller gave.
            let missing: Vec<_> = packages
                .iter()
                .filter(|name| !graph.packages.iter().any(|package| &package.name == *name))
                .cloned()
                .collect();
            if !missing.is_empty() {
                scope.require_packages(missing.into_iter());
                graph = self.graph(&path, &tracked, &cargo_state, scope)?;
                packages = members(&product, &packages, &graph);
            }
        }
        packages.sort();
        packages.dedup();
        let reads_crates = product
            .inputs
            .iter()
            .any(|p| !matches!(p, InputPattern::Path(_)));
        let patterns = expand(&product, &packages, &graph)?;
        let paths = inputs::resolve(&patterns, None, &graph, &tracked)
            .map_err(|e| Error::Invalid(format!("product.{name}.inputs: {e}")))?;
        let ids = inputs::object_ids(self.git.as_ref(), &path, &paths)?;
        let cargo_state = product_state(&product, &graph, &tracked, &cargo_ids);
        let exclude = whole_exclude(&product, &graph);
        let mut args = command(&product.build, &packages, &exclude);
        if let Some(tests) = tests {
            // The verb opened its own graph. Check the sources again on the build
            // host, including crate roots outside the package directory.
            let known = match packages.as_slice() {
                [package] => graph.test_targets(package),
                _ => None,
            };
            if tests.is_empty()
                || !coverage::test_build(&product.build)
                || !args.iter().any(|arg| arg == "--tests")
                || !tests.iter().all(|(test, source)| {
                    known.and_then(|all| all.get(test)) == Some(source)
                        && paths.iter().any(|path| inputs::is_within(source, path))
                })
            {
                return Err(Error::Invalid(format!("test targets changed for {name}")));
            }
            select_tests(&mut args, tests);
        }
        let hash = product_hash(&product, &args, &ids, &cargo_ids);
        // Resolve the inputs only once. An edit between two reads must never let a
        // snapshot from before the edit answer for a program built after it.
        let program_source = product.programs_from.as_ref().and_then(|name| {
            let source = manifest.products.get(name)?;
            if !supplies_programs(source, &product) {
                return None;
            }
            let args = command(&source.build, &[], &[]);
            Some((name.clone(), product_hash(source, &args, &ids, &cargo_ids)))
        });
        // The command hash distinguishes subsets. Never stamp the whole package
        // as built when Cargo only linked selected integration tests.
        let coverage = tests
            .is_none()
            .then(|| coverage::Inputs::new(&product, Arc::clone(&graph), tracked, ids))
            .flatten();
        Ok(Plan {
            measurement: None,
            request: Request {
                tree: tree.clone(),
                product: name.to_owned(),
                packages,
            },
            product,
            path,
            hash,
            program_source,
            args,
            reads: paths,
            coverage: coverage.map(Arc::new),
            graph,
            cargo_state,
            exclude,
            reads_crates,
            reserve: None,
            sweep_cores: None,
        })
    }

    /// [`ignite_core::traits::Builds::selected`]: `packages`, or none when the product's build
    /// would build the whole workspace for them because their features differ from the whole
    /// workspace's, or when that cannot be told. A product whose build says no `{packages}`
    /// builds the same thing for any caller, so `packages` are what the caller selects.
    pub(super) fn selected_packages(
        &self,
        tree: &TreeId,
        product: &str,
        packages: &[String],
    ) -> Vec<String> {
        let Ok(plan) = self.plan(tree, product, packages) else {
            return Vec::new();
        };
        if plan.request.packages.is_empty() {
            return packages.to_vec();
        }
        if super::coverage::test_build(&plan.product.build) && plan.reads_crates {
            return if self.equivalent_features(&plan) {
                plan.request.packages
            } else {
                Vec::new()
            };
        }
        match self.differing_features(&plan) {
            Ok(differing) if differing.is_empty() => plan.request.packages,
            _ => Vec::new(),
        }
    }

    pub(super) fn compare_features(
        &self,
        plan: &super::Plan,
    ) -> std::result::Result<Comparison, ignite_core::traits::BuildResult> {
        if !plan.reads_crates || plan.request.packages.is_empty() {
            return Ok(Comparison::default());
        }
        let whole_key = WholeKey {
            dir: plan.product.dir.clone().unwrap_or_default(),
            cargo_state: plan.cargo_state.clone(),
            exclude: plan.exclude.clone(),
        };
        let key = (whole_key.clone(), plan.request.packages.clone());
        if let Some(comparison) = super::lock(&self.state).features.get(&key).cloned() {
            return Ok(comparison);
        }
        let whole = self.whole_feature_tree(plan, whole_key)?;
        let subset = self.feature_tree(plan, &plan.request.packages)?;
        let comparison = compare(&whole, &subset, &plan.request.packages);
        super::lock(&self.state)
            .features
            .insert(key, comparison.clone());
        Ok(comparison)
    }
}
