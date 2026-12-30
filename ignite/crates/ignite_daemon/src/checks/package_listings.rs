//! Reusing a `nextest` family's newest listing for the packages whose test names cannot have
//! changed (see "Kept listings" in `docs/ignite.md`).
//!
//! A `nextest` family's listing hash covers every package of its workspace, so a change to one
//! card file missed the kept listing of the game's test family, and listing it again built
//! every test binary of the workspace: 405 s and 97 crates for a one-line change. Yet a
//! package's test names are fixed by the package's own files (its manifest among them), what
//! its build script and `include_str!` read (its observed reads), the manifests of the members
//! that depend on it, directly or through other members (they can enable its features, and so
//! its `#[cfg(feature = ...)]` tests), the workspace's root manifest, the toolchain, Cargo and
//! nextest configuration, and the family's commands. No package here gets tests from another
//! package's code: the repository has no procedural macros and no exported macro that writes a
//! test. A package also hashes its reachable lock entries and the manifests
//! that supply features to its dependencies.
//!
//! So a `nextest` listing also keeps one hash per package over exactly those inputs. When a
//! tree misses the kept listing, the family's newest listing is compared package by package:
//! with no package changed it serves as it is and nothing is built; otherwise a family whose
//! `list` says `{packages}` is listed for the changed packages alone, and their tests replace
//! theirs in the newest listing. A family that cannot be listed for some packages is listed
//! whole, as before.
//!
//! The listing that `ignite test` makes for a name lacks the other packages' tests, so it never
//! replaces the newest listing. What it found of each package is remembered for its tree, with
//! the package's hash (see [`recent`]), so the next name lists only what that does not answer.
//! A tree without a whole-family inventory can also reuse the scoped listing from an earlier
//! focused command, including the packages it shares with another selection.

mod recent;

pub(super) use recent::RecentPackages;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ignite_core::ids::{CheckName, InputHash, Oid};
use ignite_core::inputs::{self, CrateGraph, Package};
use ignite_core::manifest::{Adapter, Family, InputPattern};
use ignite_core::protocol::hub::{ListingKey, RunStage};

use super::listings::{Declared, Kept, Listing, Origin};
use super::observed;
use super::{CheckRun, Checks, ListError, OpenTree, RunOptions};
use crate::server::Context;

/// Add listings of already prepared packages to a fresh scoped listing.
pub(super) fn join_scoped(
    mut fresh: Listing,
    reused: impl IntoIterator<Item = Listing>,
) -> Listing {
    if matches!(fresh.origin, Origin::Scoped) {
        for listing in reused {
            fresh.checks.extend(listing.checks);
            if let (Some(reads), Some(other)) = (&mut fresh.reads, listing.reads) {
                for (package, paths) in other {
                    let combined = reads.entry(package).or_default();
                    combined.extend(paths);
                    combined.sort();
                    combined.dedup();
                }
            }
        }
    }
    fresh
}

/// What a `nextest` family's newest listing still says for the tree at hand.
#[derive(Debug)]
pub(crate) enum Reuse {
    /// No package's test names can have changed: the newest listing serves as it is.
    Whole(Kept),
    /// The packages in `changed` must be listed again; `base` holds every other package's.
    Partial { base: Kept, changed: Vec<String> },
    /// `ignite test` named checks that only some packages can hold: `base` holds those
    /// packages' tests, and of those packages, the ones in `changed` must be listed again.
    Named { base: Kept, changed: Vec<String> },
}

impl Reuse {
    /// This reuse for the packages of `scope` alone, which are all that can hold the checks
    /// `ignite test` named, or as it is when there is no scope.
    pub(crate) fn within(self, scope: Option<&Vec<String>>) -> Self {
        let Some(scope) = scope else {
            return self;
        };
        let (mut base, mut changed) = match self {
            Self::Whole(base) => (base, Vec::new()),
            Self::Partial { base, changed } | Self::Named { base, changed } => (base, changed),
        };
        base.checks
            .retain(|c| c.package.as_ref().is_some_and(|p| scope.contains(p)));
        changed.retain(|p| scope.contains(p));
        Self::Named { base, changed }
    }
}

impl Checks {
    /// How much of the newest listing of `name` the tree can reuse, or `None` when it must be
    /// listed whole: the family is not a `nextest` family this machine runs, it has no newest
    /// listing with package hashes, or a package changed and the family cannot be listed for
    /// some packages only.
    pub(crate) fn reuse(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        family: &Family,
    ) -> Option<Reuse> {
        if family.adapter != Adapter::Nextest || !self.families().any(|(own, _)| own == name) {
            return None;
        }
        let base = self.latest_listing(name)?;
        let old = base.packages.clone()?;
        if base.checks.iter().any(|c| c.package.is_none()) {
            return None;
        }
        let now = self.package_hashes(ctx, tree, family, &base)?;
        let changed: BTreeSet<String> = now
            .keys()
            .chain(old.keys())
            .filter(|p| now.get(*p) != old.get(*p))
            .cloned()
            .collect();
        if changed.is_empty() {
            return Some(Reuse::Whole(Kept {
                packages: Some(now),
                ..base
            }));
        }
        if !Self::lists_packages(family) {
            return None;
        }
        // A package that is gone needs no listing: its tests leave with it.
        let changed = changed
            .into_iter()
            .filter(|p| now.contains_key(p))
            .collect();
        let changed = self.with_dependents(ctx, tree, family, changed);
        Some(Reuse::Partial { base, changed })
    }

    /// `changed`, or `changed` with the family's `scope_dependents` that depend on it when only
    /// the larger selection can be built without the rest of the workspace.
    ///
    /// Cargo can give a package other features alone than in its workspace, and the build
    /// manager then builds the whole workspace. The gate already selects these dependents. The
    /// release family's own run did not, so each time the tip moved over an edit to one package,
    /// a landing built and listed every package of the workspace again.
    fn with_dependents(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        family: &Family,
        changed: Vec<String>,
    ) -> Vec<String> {
        if changed.is_empty()
            || family.scope_dependents.is_empty()
            || !Self::selected(ctx, tree, family, &changed).is_empty()
        {
            return changed;
        }
        let product = family.needs.first();
        let Some(product) = product.and_then(|p| self.settings.manifest.products.get(p)) else {
            return changed;
        };
        let edited = changed.iter().cloned().collect();
        let mut wider = super::gate::touched_members(tree, product, &edited, family);
        wider.extend(changed.iter().cloned());
        wider.sort();
        wider.dedup();
        if wider == changed || Self::selected(ctx, tree, family, &wider).is_empty() {
            return changed;
        }
        wider
    }

    /// The listing made from `base` and a fresh listing of the `changed` packages: `base`'s
    /// tests of every other package, then the fresh tests, with the fresh observed reads of the
    /// changed packages. A fresh listing of the whole family is returned as it is.
    pub(crate) fn merged(
        base: Kept,
        changed: &[String],
        fresh: Listing,
        key: Option<ListingKey>,
    ) -> Listing {
        if !matches!(fresh.origin, Origin::Scoped) {
            return fresh;
        }
        // A package the fresh listing holds tests of is taken from it, even one that did not
        // change, so no test is listed twice.
        let mut changed: BTreeSet<String> = changed.iter().cloned().collect();
        changed.extend(fresh.checks.iter().filter_map(|c| c.package.clone()));
        let is_changed = |package: Option<&String>| package.is_some_and(|p| changed.contains(p));
        let mut checks: Vec<_> = base
            .checks
            .into_iter()
            .filter(|c| !is_changed(c.package.as_ref()))
            .collect();
        checks.extend(fresh.checks);
        let mut reads = base.reads.unwrap_or_default();
        reads.retain(|p, _| !changed.contains(p.as_str()));
        for (package, paths) in fresh.reads.unwrap_or_default() {
            if changed.contains(package.as_str()) {
                reads.insert(package, paths);
            }
        }
        Listing {
            partial: false,
            checks,
            origin: Origin::Made { key },
            reads: Some(reads),
        }
    }

    /// Lists the packages that could hold the checks `ignite test` named, from
    /// [`Reuse::Named`]'s `base` and a fresh listing of `changed`, building nothing when no
    /// package changed. The listing lacks every other package's tests, so it is not kept.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn list_named(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        (name, family): (&str, &Family),
        options: &RunOptions,
        run: &mut CheckRun,
        key: Option<ListingKey>,
        (mut base, mut changed): (Kept, Vec<String>),
    ) -> std::result::Result<Listing, ListError> {
        let agent = options.stage == RunStage::Agent && options.verb == "test";
        let remembers = agent && !family.machine_relative;
        if remembers {
            self.take_recent(ctx, tree, (name, family), &mut base, &mut changed);
        }
        if changed.is_empty() {
            run.listings_kept += 1;
            return Ok(Listing {
                partial: false,
                checks: base.checks,
                origin: Origin::Scoped,
                reads: base.reads,
            });
        }
        let scope = Some(changed.as_slice());
        // Hashed before the listing too: an edit during it must not be filed with its names.
        let before = (remembers && !tree.test_selections.contains_key(name))
            .then(|| self.recent_hashes(ctx, tree, (name, family), &BTreeMap::new()))
            .flatten();
        // Only the freshly discovered packages can supply the gate's scoped listing.
        let fresh = self.list_remembering_foreign(
            ctx,
            tree,
            (name, family),
            options,
            run,
            key,
            None,
            scope,
        )?;
        let scoped = matches!(fresh.origin, Origin::Scoped);
        if let Some(before) = before.filter(|_| scoped) {
            self.remember_recent(ctx, tree, (name, family), &changed, &fresh, &before);
        }
        let mut listing = Self::merged(base, &changed, fresh, None);
        if scoped {
            listing.origin = Origin::Scoped;
        }
        Ok(listing)
    }

    /// The hash of what can change each package's test names, for every package whose tests
    /// `listing` may hold (see the module's header). `None` when the tree cannot be read, or a
    /// test of `listing` belongs to no package the hash can cover.
    pub(crate) fn package_hashes(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        family: &Family,
        listing: &Kept,
    ) -> Option<BTreeMap<String, InputHash>> {
        let packages = self.listed_packages(tree, family, listing);
        // A test of a package the crate graph does not hold, or that the family's commands
        // leave out, has no inputs this hash can name.
        let unknown = listing
            .checks
            .iter()
            .any(|c| c.package.as_ref().is_none_or(|p| !packages.contains(p)));
        if unknown {
            return None;
        }
        if family.listing_uses_compile_inputs && listing.reads.is_none() {
            return None;
        }
        let reads = listing
            .reads
            .as_ref()
            .map_or_default(|reads| observed::tracked_only(reads, &tree.tracked));
        // A newest listing can also come from a different key or an older manifest.
        // Never let this fallback bypass a changed declaration or an unreadable file.
        let declared = if !ctx.config.gate.zero_extra_builds || family.list_inputs.is_empty() {
            None
        } else {
            if family.machine_relative || !family.digest_inputs.is_empty() {
                return None;
            }
            Some(Declared::read(self, tree, family, &packages)?)
        };
        let shared = Self::shared_paths(tree, family, &packages);
        let tracked: std::collections::HashSet<_> =
            tree.tracked.iter().map(String::as_str).collect();
        let mut own: Vec<(String, Vec<String>)> = Vec::new();
        for package in &packages {
            let Some(found) = tree.graph.packages.iter().find(|p| p.name == *package) else {
                continue;
            };
            let mut paths = shared.clone();
            paths.push(found.dir.clone());
            for name in inputs::closure(package, &tree.graph).ok()? {
                let member = tree.graph.packages.iter().find(|p| p.name == name)?;
                let lock = inputs::lock_input(member);
                if tracked.contains(inputs::lock_file(&lock)?) {
                    paths.push(lock);
                }
                let manifest = join(&member.dir, "Cargo.toml");
                if tracked.contains(manifest.as_str()) {
                    paths.push(manifest);
                }
            }
            paths.extend(found.target_dirs.iter().cloned());
            paths.extend(
                Self::dependent_manifests(&tree.graph, found)
                    .into_iter()
                    .filter(|p| tracked.contains(p.as_str())),
            );
            paths.extend(reads.get(package).into_iter().flatten().cloned());
            if !family.listing_uses_compile_inputs {
                let extra = family.package_patterns(Some(package));
                paths.extend(
                    inputs::resolve(extra, Some(package), &tree.graph, &tree.tracked).ok()?,
                );
            }
            paths.sort();
            paths.dedup();
            own.push((package.clone(), paths));
        }
        let mut every: Vec<String> = own.iter().flat_map(|(_, p)| p.iter().cloned()).collect();
        every.sort();
        every.dedup();
        let ids = inputs::object_ids(ctx.git.as_ref(), &tree.path, &every).ok()?;
        let ids: HashMap<String, Oid> = Self::listing_ids(ctx, tree, family, ids)
            .into_iter()
            .collect();
        Some(
            own.into_iter()
                .map(|(package, paths)| {
                    let found: Vec<(String, Oid)> = paths
                        .into_iter()
                        .filter_map(|p| ids.get(&p).map(|oid| (p, oid.clone())))
                        .collect();
                    let mut hash = self.listing_hash(family, &found);
                    if let Some(inputs) = &declared {
                        hash = inputs.key(&hash, &package);
                    }
                    (package, hash)
                })
                .collect(),
        )
    }

    /// The packages whose tests a `nextest` family's listing can hold: the packages of the
    /// workspaces its listed tests belong to, less those its whole-workspace command leaves
    /// out, and only those its `list` names with `-p` when it names any.
    fn listed_packages(&self, tree: &OpenTree, family: &Family, listing: &Kept) -> Vec<String> {
        let graph = &tree.graph;
        let holding: BTreeSet<&str> = listing
            .checks
            .iter()
            .filter_map(|c| c.package.as_deref())
            .filter_map(|p| graph.packages.iter().find(|found| found.name == p))
            .map(|p| p.workspace.as_str())
            .collect();
        let named = named_packages(family.list.as_deref().unwrap_or_default());
        let exclude = self.nextest_exclude(family, graph);
        graph
            .packages
            .iter()
            .filter(|p| holding.contains(p.workspace.as_str()))
            .filter(|p| named.is_empty() || named.contains(&p.name))
            .filter(|p| !exclude.contains(&p.name))
            .map(|p| p.name.clone())
            .collect()
    }

    /// A digest naming the external target directories of every package in `closure` for a
    /// `nextest` family, or `None` when none of those packages has targets outside its own
    /// directory. Mixed into the family's listing hash so a kept listing made before external
    /// target directories were hashed (or with a different target layout) is never reused.
    pub(super) fn external_targets_digest(
        family: &Family,
        closure: &[String],
        graph: &CrateGraph,
    ) -> Option<String> {
        if family.adapter != Adapter::Nextest {
            return None;
        }
        let mut entries: Vec<(&str, &[String])> = closure
            .iter()
            .filter_map(|name| graph.packages.iter().find(|p| p.name == *name))
            .filter(|p| !p.target_dirs.is_empty())
            .map(|p| (p.name.as_str(), p.target_dirs.as_slice()))
            .collect();
        if entries.is_empty() {
            return None;
        }
        entries.sort_by_key(|(name, _)| *name);
        let mut digest = String::from("external-targets:");
        for (name, dirs) in entries {
            digest.push_str(name);
            digest.push('=');
            digest.push_str(&dirs.join(","));
            digest.push(';');
        }
        Some(digest)
    }

    /// The manifests of `package` and of every member of its workspace that depends on it,
    /// directly or through other members, development dependencies included: each can enable
    /// features of `package`, and so change which of its tests exist.
    fn dependent_manifests(graph: &CrateGraph, package: &Package) -> Vec<String> {
        let members: Vec<&Package> = graph
            .packages
            .iter()
            .filter(|p| p.workspace == package.workspace)
            .collect();
        let mut found: BTreeSet<&str> = BTreeSet::from([package.dir.as_str()]);
        let mut queue = vec![package.dir.as_str()];
        while let Some(dir) = queue.pop() {
            for member in &members {
                if member.dep_dirs.iter().any(|d| d == dir) && found.insert(&member.dir) {
                    queue.push(&member.dir);
                }
            }
        }
        found
            .into_iter()
            .map(|dir| join(dir, "Cargo.toml"))
            .collect()
    }

    /// The paths every package's hash covers: each root manifest, toolchain file, Cargo
    /// configuration and nextest configuration of the workspaces holding `packages` (in each
    /// workspace's home directory and at its root, where nextest reads its configuration, and at
    /// the repository root). By default, also the declared paths that its listing may read.
    /// Neither the lock file nor another member's manifest is among them: see the module's
    /// header.
    fn shared_paths(tree: &OpenTree, family: &Family, packages: &[String]) -> Vec<String> {
        let graph = &tree.graph;
        let holding = || graph.packages.iter().filter(|p| packages.contains(&p.name));
        let workspaces: BTreeSet<&str> = holding().map(|p| p.workspace.as_str()).collect();
        let roots: BTreeSet<&str> = holding().map(|p| p.root.as_str()).collect();
        let mut paths: Vec<String> = Vec::new();
        for workspace in workspaces.into_iter().chain(roots) {
            for name in [
                "Cargo.toml",
                "rust-toolchain.toml",
                "rust-toolchain",
                ".cargo/config.toml",
                ".cargo/config",
                ".config/nextest.toml",
            ] {
                paths.push(join(workspace, name));
            }
        }
        for name in [
            "rust-toolchain.toml",
            "rust-toolchain",
            ".cargo/config.toml",
            ".cargo/config",
            ".config/nextest.toml",
        ] {
            paths.push(name.to_owned());
        }
        paths.retain(|p| tree.tracked.contains(p));
        if !family.listing_uses_compile_inputs {
            let declared: Vec<InputPattern> = family
                .inputs
                .iter()
                .filter(|p| matches!(p, InputPattern::Path(_)))
                .cloned()
                .collect();
            if let Ok(more) = inputs::resolve(&declared, None, graph, &tree.tracked) {
                paths.extend(more);
            }
        }
        paths.sort();
        paths.dedup();
        paths
    }
}

/// The packages a command names with `-p <package>` or `--package <package>`.
fn named_packages(command: &str) -> Vec<String> {
    let words: Vec<&str> = command.split_whitespace().collect();
    words
        .windows(2)
        .filter(|w| w[0] == "-p" || w[0] == "--package")
        .map(|w| w[1].to_owned())
        .collect()
}

fn join(dir: &str, name: &str) -> String {
    if dir.is_empty() {
        name.to_owned()
    } else {
        format!("{dir}/{name}")
    }
}

/// One set of test targets for listing and running named checks in an open tree.
/// A new open tree resolves the names again from its own Cargo metadata.
pub(super) struct TestSelection {
    pub(super) product: String,
    package: String,
    pub(super) targets: inputs::TestTargets,
}

impl OpenTree {
    pub(super) fn tests_for(&self, family: &str, packages: &[String]) -> Option<&TestSelection> {
        let selection = self.test_selections.get(family)?;
        // An empty selection means the feature comparison required the whole workspace.
        (packages == std::slice::from_ref(&selection.package)).then_some(selection)
    }

    pub(super) fn select_test_args(
        &self,
        family: &str,
        packages: &[String],
        args: &mut Vec<String>,
    ) {
        if let Some(selection) = self.tests_for(family, packages) {
            crate::build::select_tests(args, &selection.targets);
        }
    }
}

/// Whether a family's `run` command is `cargo nextest run`, alone or after a wrapper that
/// starts it (the client's families run it through a program that finds the recordings).
/// The wrapper passes the target flags on, so Cargo builds the same targets in every step.
pub(super) fn wraps_nextest_run(run: &str) -> bool {
    let words: Vec<&str> = run.split_whitespace().collect();
    words.windows(3).any(|w| w == ["cargo", "nextest", "run"])
}

impl Checks {
    /// The product whose build, the family's listing and its run compile the same test
    /// targets: the first product the family needs, which `list_needs` must also start
    /// with when the listing needs fewer products. The other products a family needs are
    /// programs or environments that no package selection reaches.
    fn test_build_product(family: &Family) -> Option<&String> {
        let product = family.needs.first()?;
        let listed = family.list_needs.as_ref().unwrap_or(&family.needs);
        (listed.first() == Some(product)).then_some(product)
    }

    /// [`Checks::select_named_tests`] for the words of an `ignite test`, when every one names
    /// a test binary: `<family>:<package>::<target or module>::<start of a test's name>`,
    /// without a glob. Such a word matches only checks that begin with it, so they are all in
    /// the binaries selected. Any other word needs the whole package discovered.
    pub(crate) fn select_focused_tests(&self, tree: &mut OpenTree, words: &[&str]) {
        let mut names = Vec::new();
        let mut scopes = BTreeMap::<String, Vec<String>>::new();
        for word in words {
            let Some((family, path)) = word.split_once(':') else {
                return;
            };
            let Some((package, _)) = path.split_once("::") else {
                return;
            };
            let (Ok(name), false) = (CheckName::new(*word), word.contains(['*', '?'])) else {
                return;
            };
            names.push(name);
            let packages = scopes.entry(family.to_owned()).or_default();
            if !packages.iter().any(|known| known == package) {
                packages.push(package.to_owned());
            }
        }
        self.select_named_tests(tree, &names, &scopes);
    }

    pub(crate) fn select_named_tests(
        &self,
        tree: &mut OpenTree,
        names: &[CheckName],
        scopes: &BTreeMap<String, Vec<String>>,
    ) {
        for (family, packages) in scopes {
            // Cargo applies every --test to the package selection as a whole.
            let [package] = packages.as_slice() else {
                continue;
            };
            if let Some(selection) = self.test_selection(tree, names.iter(), family, package) {
                tree.test_selections.insert(family.clone(), selection);
            }
        }
    }

    /// Find a single package that holds the batch union from the names themselves.
    /// The selector verifies every name before discovery can skip other harnesses.
    pub(super) fn select_batch_tests<'a>(
        &self,
        tree: &mut OpenTree,
        family: &str,
        names: impl Iterator<Item = &'a CheckName>,
    ) -> Option<String> {
        let mut names = names.peekable();
        let (_, path) = names.peek()?.as_str().split_once(':')?;
        let (package, _) = path.split_once("::")?;
        let selection = self.test_selection(tree, names, family, package)?;
        tree.test_selections.insert(family.to_owned(), selection);
        Some(package.to_owned())
    }

    fn test_selection<'a>(
        &self,
        tree: &OpenTree,
        names: impl Iterator<Item = &'a CheckName>,
        name: &str,
        package: &str,
    ) -> Option<TestSelection> {
        let manifest = &self.settings.manifest;
        let family = &manifest.families.get(name)?.family;
        let product = Self::test_build_product(family)?;
        let build = manifest.products.get(product)?;
        let list = family.list.as_deref()?;
        let run = family.run.as_deref()?;
        if !Self::lists_packages(family)
            || !crate::build::can_share_listing_packages(build, list)
            || !wraps_nextest_run(run)
            || !run.split_whitespace().any(|arg| arg == "{packages}")
            || ![&build.build, list, run]
                .iter()
                .all(|cmd| cmd.split_whitespace().any(|arg| arg == "--tests"))
            || !family.inputs.contains(&InputPattern::CrateClosure)
        {
            return None;
        }
        let known = tree.graph.test_targets(package)?;
        let mut targets = inputs::TestTargets::new();
        for check in names.filter(|check| check.family() == name) {
            let (_, path) = check.as_str().split_once(':')?;
            let (member, path) = path.split_once("::")?;
            let (first, _) = path.split_once("::")?;
            if member != package {
                return None;
            }
            // `first` names an integration test, a module of the library, or both: the two
            // spell their checks alike, so build the library whenever there is one.
            let library = known.get_key_value(inputs::LIBRARY);
            let integration = known.get_key_value(first);
            if library.is_none() && integration.is_none() {
                return None;
            }
            for (target, source) in library.into_iter().chain(integration) {
                // An empty source marks a target that needs a feature.
                if !tree.tracked.contains(source) {
                    return None;
                }
                targets.insert(target.clone(), source.clone());
            }
        }
        let runnable = known.values().filter(|source| !source.is_empty()).count();
        (!targets.is_empty() && targets.len() < runnable).then(|| TestSelection {
            package: package.to_owned(),
            product: product.clone(),
            targets,
        })
    }
}
