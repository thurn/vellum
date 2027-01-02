//! Which families a change can affect, decided before anything is listed or built (see
//! "Landing" in `docs/ignite.md`).
//!
//! A family is out of scope when no changed path matches anything its checks can read: its
//! `inputs`, `package_inputs` and `digest_inputs`, the inputs of the products it needs, the
//! lock file, manifest and toolchain file of every Cargo workspace those name, the manifest
//! file that declares the family, and every input of their own that its checks printed in its
//! kept listing (with the directory of each such file, where a new check would appear). A
//! family one of whose checks is named after a file the change edits stays in scope too. A
//! `jsonl` family with no kept listing for the tree's inputs cannot be judged, since its checks
//! may print inputs of their own, and stays in scope to be listed (the gate then drops each
//! check the change cannot affect, see `unaffected.rs`), unless it declares every
//! input its checks may print (`check_inputs`): it is then judged by those and its declared
//! inputs. A family whose checks carry digests has a kept listing only when it declares
//! `digest_inputs`. Without `check_inputs`, a landing that touches none of a family's inputs
//! still lists it whenever no machine has yet kept a listing of the tip it is based on, which
//! for a family whose listing plays every check's subject costs as much as running them all. A family in the always set is treated the same way: it blocks
//! every landing its inputs touch, so it too is left out when the change touches none of them.
//!
//! A recent product catch does not bring its family into scope. The gate runs one check of such
//! a catch for a change to the area of its culprit (see `plan::GateCatches`), but a check whose
//! family the change cannot affect has the same inputs, and so the same result, as at the base.
//! Until 2026-12-03 a catch kept its family in scope whatever the change touched. Every file
//! directly under `data/` is in one area, `data`, so a landing that changed only a shell script
//! and the efficiency log built the client and the engine's tests and ran 1,992 Rust tests,
//! 16 minutes in all. In the week before, 39 landings changed no file that the engine's or the
//! client's families read and still ran them, about 570 minutes of gates.
//!
//! A `nextest` family with no kept listing is judged by its declared inputs too. Its checks
//! print no inputs of their own: each test reads its package's closure, the family's `inputs`
//! and its package's `package_inputs`, all declared in the manifest, so the declared inputs
//! cover every check the family could list. On 2026-11-19 a change to one card file listed
//! Ignite's own test family (62 s waiting for Cargo's lock) and built its tests, because Ignite
//! changes land every few minutes and the family's kept listing rarely matched the tree.
//!
//! A change that the express paths (`ignite.toml`) cover entirely also judges any other family
//! with no kept listing by its declared inputs, so a fresh tree lists no unrelated family for a
//! change confined to Ignite's own files. Families in the always set are still listed.
//!
//! When a family is judged by its declared inputs, `crate-closure` stands for the packages of the
//! workspaces the family reaches ([`Checks::closure_packages`]), as in its listing hash.
//!
//! A `nextest` family's kept listing also names what its builds were observed to read (see
//! `observed`), and the kept read lists of its packages name what its tests opened at run time
//! (see `run_reads`). Both count like inputs the family declares.
//!
//! In a family with a kept listing, `crate-closure` stands for the packages its checks belong
//! to, with the packages each depends on, not for every package of every workspace. A change
//! to Ignite's own crates once kept the game's Rust test families in scope, because their
//! `crate-closure` reached every package the checkout holds.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use ignite_core::ids::{CheckName, InputHash};
use ignite_core::inputs::{self, ChangedPaths, CrateGraph};
use ignite_core::manifest::{Adapter, Family, InputPattern};
use ignite_git::changed::WorktreeChanges;

use super::listings::Kept;
use super::{Checks, Listed, OpenTree, observed, plan, run_reads};
use crate::server::Context;

/// Deletion evidence from before listing. Listing again can discard the only record of
/// a deleted path, and a family's listing might itself need a cold build.
#[derive(Default)]
pub(super) struct GateChanges<'a> {
    /// The paths are from a tip move after a passing gate.
    rechecking: bool,
    repair_families: BTreeSet<String>,
    pub unchanged: inputs::UnchangedLocks,
    pub paths: &'a [String],
    pub deleted: &'a [String],
    /// Opted-in families with a valid listing key but no listing for this tree.
    /// A failure to resolve the key is not evidence that the family can be skipped.
    pub cold: BTreeSet<String>,
    pub deleted_input_families: BTreeSet<String>,
    pub deleted_input_checks: BTreeSet<CheckName>,
    pub digest_changed_checks: BTreeSet<CheckName>,
    /// Each family whose rules the change edits, with the hash of those rules, unless the family's
    /// rule sample already passed under them in an earlier gate (see `rule_sample`).
    pub rules: BTreeMap<String, String>,
}

impl<'a> From<&'a WorktreeChanges> for GateChanges<'a> {
    fn from(changes: &'a WorktreeChanges) -> Self {
        Self {
            unchanged: changes.unchanged.clone(),
            paths: &changes.paths,
            deleted: &changes.deleted,
            ..Self::default()
        }
    }
}

impl GateChanges<'_> {
    /// Whether the landing's ticket fixes a regression of `family`.
    pub(super) fn repairs(&self, family: &str) -> bool {
        self.repair_families.contains(family)
    }

    /// Whether only the whole listing of `family` can say which of its checks the change forces:
    /// it deletes an input one of them read, or it edits what their digests come from or the
    /// rules they judge by.
    pub(super) fn need_listing(&self, name: &str, family: &Family) -> bool {
        self.deleted_input_families.contains(name)
            || !family.digest_gate_patterns(self.paths).is_empty()
            || self.rules.contains_key(name)
    }

    /// The Git index can still name a file the worktree has deleted but not staged.
    pub(super) fn remove_deleted_paths(&self, tree: &mut OpenTree) {
        if !self.deleted.is_empty() {
            let deleted: HashSet<_> = self.deleted.iter().collect();
            tree.tracked.retain(|path| !deleted.contains(path));
        }
    }
}

impl Checks {
    /// Splits `families` into those `changed` can affect, in order, and the names of those it
    /// cannot.
    pub(super) fn scope<'a>(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        families: &[(&'a str, &'a Family)],
        changed: &[String],
    ) -> (Vec<(&'a str, &'a Family)>, Vec<String>) {
        self.scope_with_deletions(
            ctx,
            tree,
            families,
            &mut GateChanges {
                paths: changed,
                rechecking: !changed.is_empty(),
                ..GateChanges::default()
            },
        )
    }

    /// A ticket must prove its own checks even when its fix already reached staging
    /// and there are no changed paths. Recent catches still follow ordinary path scope.
    pub(super) fn gate_scope<'a>(
        &'a self,
        ctx: &Context,
        tree: &mut OpenTree,
        changes: &mut GateChanges<'_>,
        catches: &plan::GateCatches,
        options: &super::RunOptions,
    ) -> (Vec<(&'a str, &'a Family)>, Vec<String>) {
        changes.repair_families = catches
            .regressions
            .iter()
            .filter(|(_, ticket)| options.ticket.as_ref() == Some(*ticket))
            .map(|(check, _)| check.family().to_owned())
            .collect();
        let required = super::gate::required_families(catches, options);
        let regression: Vec<_> = self
            .families()
            .filter(|(_, f)| f.kind == ignite_core::manifest::Kind::Regression)
            .filter(|(name, f)| {
                (!f.scheduled(&ctx.config) && f.gate_admits(changes.paths))
                    || required.contains(name)
            })
            .collect();
        if options.class == ignite_core::protocol::Class::Land
            && ctx.config.gate.streaming()
            && !options.rerun
        {
            let hashes = self.gate_listing_hashes(ctx, tree, &regression);
            self.scope_with_hashes(ctx, tree, &regression, changes, hashes)
        } else {
            self.scope_with_deletions(ctx, tree, &regression, changes)
        }
    }

    pub(super) fn scope_with_deletions<'a>(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        families: &[(&'a str, &'a Family)],
        changes: &mut GateChanges<'_>,
    ) -> (Vec<(&'a str, &'a Family)>, Vec<String>) {
        let hashes = self.listing_hashes(ctx, tree, families);
        self.scope_with_hashes(ctx, tree, families, changes, hashes)
    }

    fn scope_with_hashes<'a>(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        families: &[(&'a str, &'a Family)],
        changes: &mut GateChanges<'_>,
        hashes: HashMap<String, InputHash>,
    ) -> (Vec<(&'a str, &'a Family)>, Vec<String>) {
        let paths = changes.paths;
        // Each family's patterns are tested against the changed paths, indexed once, so a change
        // of thousands of files is not matched path by path for every family and listed check.
        let mut index = ChangedPaths::new(paths);
        index.unchanged = changes.unchanged.clone();
        let deleted = ChangedPaths::new(changes.deleted);
        changes.cold = families
            .iter()
            .filter(|(name, family)| {
                !family.gate_skip_under.is_empty() && hashes.contains_key(*name)
            })
            .map(|(name, _)| (*name).to_owned())
            .collect();
        let kept = self.kept_for(hashes);
        changes.cold.retain(|name| !kept.contains_key(name));
        let express_only = ctx
            .config
            .express
            .as_ref()
            .is_some_and(|express| express.covers(paths));
        let mut affected = Vec::new();
        let mut left_out = Vec::new();
        for &(name, family) in families {
            let listing = kept.get(name);
            if !changes.deleted.is_empty() {
                let latest = listing
                    .is_none()
                    .then(|| self.latest_listing(name))
                    .flatten();
                let previous = listing.map(|(_, kept)| kept.as_ref()).or(latest.as_ref());
                self.note_deleted_inputs(ctx, tree, (name, family), previous, &deleted, changes);
            }
            let in_scope = match listing {
                _ if changes.deleted_input_families.contains(name)
                    || changes.repair_families.contains(name)
                    // A name trigger can be outside the inputs printed by the adapter.
                    || !family.touched_gate_inputs(paths).is_empty() =>
                {
                    true
                }
                // A missing listing can hide a generated input of a release test.
                // Re-key its tests before accepting any passes from the older tip.
                None if changes.rechecking
                    && family.adapter == Adapter::Nextest
                    && ctx.config.repository.release_family.as_deref() == Some(name) =>
                {
                    true
                }
                // A family without a kept listing cannot be judged from what its checks
                // printed. When the express paths cover the whole change, the family's
                // declared inputs are judged instead, unless it is in the always set, whose
                // checks read repository-wide files its inputs do not name.
                None if family.adapter == Adapter::Nextest || (express_only && !family.always) => {
                    let patterns = self.declared_patterns(ctx, tree, name, family);
                    inputs::touches(&patterns, &tree.graph, &index).unwrap_or(true)
                }
                // A family that declares every input its checks may print is judged by those
                // and its declared inputs, as if its listing were kept.
                None if !family.check_inputs.is_empty() => {
                    let mut patterns = self.declared_patterns(ctx, tree, name, family);
                    patterns.extend(family.check_inputs.iter().cloned().map(InputPattern::from));
                    inputs::touches(&patterns, &tree.graph, &index).unwrap_or(true)
                }
                None => true,
                // A check named after a file the change edits always runs in the gate.
                Some((_, listing))
                    if listing
                        .checks
                        .iter()
                        .any(|c| plan::edited(&c.check, &index)) =>
                {
                    true
                }
                Some((_, listing)) => {
                    let mut patterns = self.scope_patterns(ctx, family);
                    patterns.extend(Self::source_patterns(tree, family, &listing.checks));
                    // What the family's builds were observed to read, which its declared
                    // inputs no longer name.
                    patterns.extend(
                        listing
                            .reads
                            .iter()
                            .flat_map(observed::every_path)
                            .map(InputPattern::Path),
                    );
                    // What the family's tests were seen to open at run time.
                    patterns.extend(self.run_read_paths(
                        ctx,
                        tree,
                        (name, family),
                        &listing.checks,
                    ));
                    let mut patterns = listed_packages(patterns, &listing.checks);
                    patterns.extend(self.manifest_file(ctx, name).map(InputPattern::Path));
                    // A pattern that cannot be matched, such as a crate that is gone, says
                    // nothing about the change, so the family is listed to find out.
                    inputs::touches(&patterns, &tree.graph, &index).unwrap_or(true)
                }
            };
            if in_scope {
                affected.push((name, family));
            } else {
                left_out.push(name.to_owned());
            }
        }
        (affected, left_out)
    }

    /// Collects matches before listing can drop old entries or defer a cold family.
    fn note_deleted_inputs(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        (name, family): (&str, &Family),
        listing: Option<&Kept>,
        deleted: &ChangedPaths,
        changes: &mut GateChanges<'_>,
    ) {
        let mut checks = BTreeSet::new();
        let patterns = self.declared_patterns(ctx, tree, name, family);
        if let Some(listing) = listing {
            checks.extend(self.checks_with_deleted_inputs(
                tree,
                family,
                listing.checks.iter(),
                deleted,
            ));
            if let Some(reads) = &listing.reads {
                let mut packages = HashMap::new();
                for listed in &listing.checks {
                    let Some(package) = &listed.package else {
                        continue;
                    };
                    if *packages.entry(package).or_insert_with(|| {
                        let closure = inputs::closure(package, &tree.graph)
                            .unwrap_or_else(|_| vec![package.clone()]);
                        let paths = observed::paths_for(reads, &closure);
                        reads_deleted(&paths, deleted)
                    }) {
                        checks.insert(listed.check.clone());
                    }
                }
            }
        }
        if run_reads::records(family) {
            // The listing hash can change while its packages' read lists still hold.
            let packages = listing.map_or_else(
                || {
                    self.closure_packages(family, &patterns, &tree.graph)
                        .into_iter()
                        .collect()
                },
                |listing| {
                    listing
                        .checks
                        .iter()
                        .filter_map(|c| c.package.clone())
                        .collect()
                },
            );
            let lists = self.read_lists(ctx, tree, (name, family), &packages);
            for (key, lists) in lists.into_values() {
                let lists = lists.or_else(|| {
                    self.cache
                        .latest_listing(&key.family)
                        .and_then(|text| serde_json::from_str::<run_reads::Lists>(&text).ok())
                });
                for (check, paths) in lists.into_iter().flatten() {
                    if reads_deleted(&paths, deleted)
                        && let Ok(check) = CheckName::new(check)
                    {
                        checks.insert(check);
                    }
                }
            }
        }
        if !checks.is_empty() || matches_deleted(&patterns, &tree.graph, deleted) {
            changes.deleted_input_families.insert(name.to_owned());
            changes.deleted_input_checks.extend(checks);
        }
    }

    /// Checks whose own declared inputs or literal family inputs match deleted paths. A
    /// family-wide glob or crate pattern (such as `client/**`) keeps the family in scope via
    /// `deleted_input_families` and busts its glob hash without forcing every check in the family
    /// outside the gate budget.
    pub(super) fn checks_with_deleted_inputs<'a>(
        &self,
        tree: &OpenTree,
        family: &Family,
        checks: impl Iterator<Item = &'a Arc<Listed>>,
        deleted: &ChangedPaths,
    ) -> BTreeSet<CheckName> {
        if deleted.is_empty() {
            return BTreeSet::new();
        }
        let observes = family.adapter == Adapter::Nextest && self.target_dir(family).is_some();
        let mut common: Vec<InputPattern> = self
            .check_patterns(family, observes)
            .into_iter()
            .chain(family.digest_inputs.iter().cloned())
            .filter(is_literal_path)
            .collect();
        common.sort_by(|a, b| format!("{a:?}").cmp(&format!("{b:?}")));
        common.dedup();
        let mut packages = HashMap::new();
        let mut found = BTreeSet::new();
        for listed in checks {
            let package = listed.package.as_deref();
            let package_match = *packages.entry(package).or_insert_with(|| {
                let patterns = common
                    .iter()
                    .chain(
                        family
                            .package_patterns(package)
                            .iter()
                            .filter(|p| is_literal_path(p)),
                    )
                    .cloned();
                matches_check_patterns(patterns, package, &tree.graph, deleted)
            });
            let own = listed.inputs.iter().cloned().map(InputPattern::from);
            if package_match || matches_check_patterns(own, package, &tree.graph, deleted) {
                found.insert(listed.check.clone());
            }
        }
        found
    }

    /// Everything a family's checks can read by its manifest alone: its listing patterns, the
    /// inputs of every product it needs and the manifest file that declares it, with
    /// `crate-closure` standing for the packages of the workspaces the family reaches.
    pub(super) fn declared_patterns(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        family: &Family,
    ) -> Vec<InputPattern> {
        let manifest = &self.settings.manifest;
        let mut patterns = self.scope_patterns(ctx, family);
        for product in family.needs.iter().filter_map(|n| manifest.products.get(n)) {
            patterns.extend(product.inputs.iter().cloned());
        }
        let closure = self.closure_packages(family, &patterns, &tree.graph);
        let mut patterns: Vec<InputPattern> = patterns
            .into_iter()
            .flat_map(|pattern| match pattern {
                InputPattern::CrateClosure => closure
                    .iter()
                    .map(|p| InputPattern::Crate(p.clone()))
                    .collect(),
                other => vec![other],
            })
            .collect();
        patterns.extend(self.manifest_file(ctx, name).map(InputPattern::Path));
        patterns
    }

    /// Whether `family` can read any of `paths`: its declared inputs, the paths of its
    /// `always_when`, or what the checks of its newest listing were seen to read. Where this
    /// machine has none, its newest listing by name alone serves (see `keep_for_reach`). A
    /// listing may predate the change, so an answer of `false` holds only for files the change
    /// did not move into the family's reach: a `jsonl` family that was never listed, and does
    /// not declare what its checks may print, can read anything.
    pub(super) fn may_read(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        (name, family): (&str, &Family),
        paths: &[String],
    ) -> bool {
        if paths.is_empty() {
            return false;
        }
        let index = ChangedPaths::new(paths);
        if !family.touched_gate_inputs(paths).is_empty()
            || self
                .command_files(ctx, name)
                .iter()
                .any(|file| index.any_matches(file))
        {
            return true;
        }
        let listing = self
            .latest_listing(name)
            .or_else(|| self.reach_listing(name));
        if listing.is_none() && family.adapter != Adapter::Nextest && family.check_inputs.is_empty()
        {
            return true;
        }
        self.touches_known_inputs(ctx, tree, (name, family), &index, listing.as_ref())
    }

    /// A previous listing can disprove a declared exclusion, but cannot by
    /// itself justify skipping discovery on another tree.
    pub(super) fn touches_known_inputs(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        (name, family): (&str, &Family),
        index: &ChangedPaths,
        listing: Option<&Kept>,
    ) -> bool {
        let mut patterns = self.declared_patterns(ctx, tree, name, family);
        let declared = family.check_inputs.iter().cloned();
        // A gate may have listed only the checks of its own edits, which `gate_list_paths` bounds.
        let bounds = family.gate_list_paths.iter().chain(&family.always_when);
        let bounds = bounds.cloned();
        patterns.extend(declared.chain(bounds).map(InputPattern::from));
        if let Some(listing) = listing {
            if listing.checks.iter().any(|c| plan::edited(&c.check, index)) {
                return true;
            }
            patterns.extend(Self::source_patterns(tree, family, &listing.checks));
            let observed = listing.reads.iter().flat_map(observed::every_path);
            patterns.extend(observed.map(InputPattern::Path));
            patterns.extend(self.run_read_paths(ctx, tree, (name, family), &listing.checks));
        }
        inputs::touches(&patterns, &tree.graph, index).unwrap_or(true)
    }

    /// Every path the kept read lists of a recording family's packages name (see
    /// `run_reads`), as patterns; none for a family that does not record them.
    fn run_read_paths(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        (name, family): (&str, &Family),
        checks: &[Arc<Listed>],
    ) -> Vec<InputPattern> {
        if !run_reads::records(family) {
            return Vec::new();
        }
        let packages: BTreeSet<String> = checks.iter().filter_map(|c| c.package.clone()).collect();
        let lists = self.read_lists(ctx, tree, (name, family), &packages);
        let paths: BTreeSet<&String> = lists
            .values()
            .filter_map(|(_, lists)| lists.as_ref())
            .flat_map(|lists| lists.values().flatten())
            .collect();
        paths.into_iter().cloned().map(InputPattern::Path).collect()
    }

    /// The manifest file that declares the family, relative to the checkout's root.
    pub(super) fn manifest_file(&self, ctx: &Context, name: &str) -> Option<String> {
        let declared = self.settings.manifest.families.get(name)?;
        group_file(ctx, &declared.group)
    }

    /// The manifest files that hold the family's commands: the one that declares it, and those
    /// that declare the products it needs to list and to run. A family that no manifest
    /// declares gets the whole manifest directory.
    pub(crate) fn command_files(&self, ctx: &Context, name: &str) -> BTreeSet<String> {
        let manifest = &self.settings.manifest;
        let Some(declared) = manifest.families.get(name) else {
            let directory = ctx.config.repository.checks.to_string_lossy();
            return BTreeSet::from([directory.replace('\\', "/")]);
        };
        let family = &declared.family;
        let products = family
            .needs
            .iter()
            .chain(family.list_needs.iter().flatten());
        products
            .filter_map(|product| manifest.product_groups.get(product))
            .chain([&declared.group])
            .filter_map(|group| group_file(ctx, group))
            .collect()
    }

    /// Build products of regression families that a landing gate for `changed` may run, judged
    /// from the manifests alone so a caller can choose a warm tree before leasing one.
    pub(crate) fn gate_products_for_paths(&self, ctx: &Context, changed: &[String]) -> Vec<String> {
        if changed.is_empty() {
            return Vec::new();
        }
        let manifest = &self.settings.manifest;
        let mut products = BTreeSet::new();
        for (name, family) in self.families() {
            if family.kind != ignite_core::manifest::Kind::Regression
                || family.scheduled(&ctx.config)
                || !family.gate_admits(changed)
            {
                continue;
            }
            if !self.family_may_touch_paths(ctx, name, family, changed) {
                continue;
            }
            products.extend(
                family
                    .needs
                    .iter()
                    .chain(family.list_needs.iter().flatten())
                    .filter(|product| manifest.products.contains_key(*product))
                    .cloned(),
            );
        }
        products.into_iter().collect()
    }

    fn family_may_touch_paths(
        &self,
        ctx: &Context,
        name: &str,
        family: &Family,
        changed: &[String],
    ) -> bool {
        let manifest = &self.settings.manifest;
        let any_matches = |glob: &str| changed.iter().any(|path| inputs::path_matches(glob, path));
        if self
            .manifest_file(ctx, name)
            .is_some_and(|f| any_matches(&f))
        {
            return true;
        }
        if family
            .always_when
            .iter()
            .chain(&family.check_inputs)
            .chain(&family.gate_list_paths)
            .chain(family.gate_inputs.values().flatten())
            .any(|glob| any_matches(glob))
        {
            return true;
        }
        let mut crate_pattern = false;
        let product_inputs = family
            .needs
            .iter()
            .chain(family.list_needs.iter().flatten())
            .filter_map(|product| manifest.products.get(product))
            .flat_map(|product| product.inputs.iter());
        for pattern in family
            .inputs
            .iter()
            .chain(&family.digest_inputs)
            .chain(product_inputs)
        {
            match pattern {
                InputPattern::Path(glob) if any_matches(glob) => return true,
                InputPattern::Path(_) => {}
                InputPattern::Crate(_)
                | InputPattern::CrateLib(_)
                | InputPattern::CrateBuild(_)
                | InputPattern::CrateClosure => crate_pattern = true,
            }
        }
        if !crate_pattern {
            return false;
        }
        let mut has_dir = false;
        for product in family
            .needs
            .iter()
            .chain(family.list_needs.iter().flatten())
            .filter_map(|product| manifest.products.get(product))
        {
            match &product.dir {
                Some(dir) if !dir.is_empty() => {
                    has_dir = true;
                    if any_matches(dir) {
                        return true;
                    }
                }
                _ => return true,
            }
        }
        !has_dir
    }
}

fn group_file(ctx: &Context, group: &str) -> Option<String> {
    let file = Path::new(&ctx.config.repository.checks).join(format!("{group}.toml"));
    Some(file.to_str()?.replace('\\', "/"))
}

fn reads_deleted(paths: &[String], deleted: &ChangedPaths) -> bool {
    paths.iter().any(|path| deleted.any_matches(path))
}

/// Whether `pattern` names a literal path rather than a glob or crate closure.
fn is_literal_path(pattern: &InputPattern) -> bool {
    matches!(pattern, InputPattern::Path(path) if !path.contains(['*', '?', '[']))
}

fn matches_deleted(patterns: &[InputPattern], graph: &CrateGraph, deleted: &ChangedPaths) -> bool {
    // An unknown crate must not hide a match to another pattern.
    patterns.iter().any(|pattern| {
        inputs::touches(std::slice::from_ref(pattern), graph, deleted).unwrap_or(false)
    })
}

fn matches_check_patterns(
    patterns: impl Iterator<Item = InputPattern>,
    package: Option<&str>,
    graph: &CrateGraph,
    deleted: &ChangedPaths,
) -> bool {
    patterns.into_iter().any(|pattern| {
        let pattern = match (pattern, package) {
            (InputPattern::CrateClosure, Some(package)) => InputPattern::Crate(package.to_owned()),
            (pattern, _) => pattern,
        };
        matches_deleted(&[pattern], graph, deleted)
    })
}

/// `patterns` with `crate-closure` standing for the packages `checks` belong to. A check's
/// `crate-closure` reads its own package and the packages that package depends on, which
/// [`inputs::touched`] follows from a `crate:` pattern. Where a check belongs to no package,
/// nothing narrower can be said, and `crate-closure` is kept.
fn listed_packages(patterns: Vec<InputPattern>, checks: &[Arc<Listed>]) -> Vec<InputPattern> {
    if !patterns.contains(&InputPattern::CrateClosure) {
        return patterns;
    }
    let Some(packages) = checks
        .iter()
        .map(|c| c.package.clone())
        .collect::<Option<std::collections::BTreeSet<String>>>()
    else {
        return patterns;
    };
    let mut narrowed: Vec<InputPattern> = patterns
        .into_iter()
        .filter(|p| *p != InputPattern::CrateClosure)
        .collect();
    narrowed.extend(packages.into_iter().map(InputPattern::Crate));
    narrowed
}
