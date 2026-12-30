//! Listing a family's checks, and keeping each listing so it is made once for the inputs it was
//! made from (see "Checks" in `docs/ignite.md`).
//!
//! A listing is kept under the family's name and its listing hash: the hash of everything the
//! family's `list` command can read, which is its `inputs`, its `package_inputs`, the inputs of
//! the products it needs, its commands and the toolchain, with `crate-closure` standing for
//! every package of the workspaces the family reaches into ([`Checks::closure_packages`]). It is looked for in this daemon's memory, then in the local
//! database, then at the hub, and the family is built and listed only when all three miss. A
//! hub that cannot be reached is a miss. A listing made here is kept in all three, so a listing
//! one machine made serves every other machine whose tree has the same listing hash.
//!
//! When the family declares `list_inputs`, those files replace the broad path inputs above.
//! The commands, toolchain, platform and digest inputs still matter.
//!
//! A listing also records the hash of its sources: what its checks' own inputs name, and, when
//! the family does not declare a closed `check_inputs` set, the directory holding each file among
//! them, so a new file beside a check's file (a new test module, a new script) also counts. When
//! `check_inputs` is declared, checks cannot print undeclared paths, so files are hashed directly
//! without widening to unrelated siblings in the same directory. A kept listing whose sources
//! differ in the tree at hand was made from other files, and the family is listed again.
//!
//! An empty listing is never kept. A package selection can list no tests, but a whole `nextest`
//! family must list tests, and a `jsonl` family that listed checks before must still list some.
//! Listings with refused checks are also never kept. A listing with check digests is reused
//! when the family declares `digest_inputs`, which says what determines those digests. A
//! machine-relative listing is published for other tip verifiers at its commit, and the
//! machine running those checks lists them afresh to observe its calibration, once per commit:
//! a later round at the same commit uses the listing this daemon made there.

mod declared;
mod failures;
mod foreign;
pub(super) use failures::tail;
mod flight;
mod history;
mod lacking;
mod scoped;
mod selected;
mod shared;
mod sources;
pub(super) use declared::Declared;
pub(super) use flight::Flights;
pub(super) use history::Signals;
pub(super) use scoped::ScopedListings;
pub(super) use selected::{CandidateListings, GatePaths};
pub(super) use shared::InputLists;
use shared::read_checks;
use sources::refuse_undeclared_inputs;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, PoisonError};

use serde::{Deserialize, Serialize};

use ignite_core::hash;
use ignite_core::ids::InputHash;
use ignite_core::inputs;
use ignite_core::manifest::{Adapter, Family, InputPattern};
use ignite_core::protocol::Class;
use ignite_core::protocol::hub::{ListingKey, NO_CALIBRATION_DIGEST};

use super::observed::{self, Reads};
use super::time_lines::Stopwatch;
use super::{
    CheckRun, Checks, ListError, Listed, ListingTime, OpenTree, RunOptions, TRIES, adapters,
    base_env, execute,
};
use crate::server::Context;

/// How many listings of one family a daemon keeps in memory. Trees at different commits ask
/// for different ones, and a Rust test family's listing is megabytes.
const IN_MEMORY: usize = 6;

/// Puts a listing in memory, first forgetting the family's others when it holds too many.
fn remember(memory: &mut HashMap<ListingKey, Arc<Kept>>, key: ListingKey, kept: Arc<Kept>) {
    let held = memory.keys().filter(|k| k.family == key.family).count();
    if held >= IN_MEMORY {
        memory.retain(|k, _| k.family != key.family);
    }
    memory.insert(key, kept);
}

/// A family's listing as it is kept in memory, in the local database and at the hub.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Kept {
    /// The hash of the listing's sources in the tree it was made in (see [`Checks::sources`]).
    pub sources: InputHash,
    /// Shared with every check keyed from the listing, and with the family's other listings in
    /// memory that hold an equal entry (see [`shared`]).
    #[serde(deserialize_with = "read_checks")]
    pub checks: Vec<Arc<Listed>>,
    /// For a `nextest` family, what each package's compile units were observed to read (see
    /// [`observed`]). A `nextest` listing without it, as older daemons kept, is not used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reads: Option<Reads>,
    /// For a `nextest` family, the hash of what can change each package's test names, by
    /// package (see `package_listings`). A listing without it is never reused for another
    /// tree's inputs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub packages: Option<BTreeMap<String, InputHash>>,
    /// For a family declaring `digest_inputs`, the hash of those inputs in the tree the
    /// listing was made in. A newest-listing reuse refuses to reuse digested checks when
    /// this hash is absent or differs in the current tree.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub digest_inputs: Option<InputHash>,
}

/// Where a family's checks came from.
#[derive(Clone, Debug)]
pub(crate) enum Origin {
    /// The listing kept under `key`, which holds while the tree's sources hash to `sources`.
    Kept { key: ListingKey, sources: InputHash },
    /// Listed now; `key` is where to keep it, or `None` when it must not be kept.
    Made { key: Option<ListingKey> },
    /// Listed now for some of the family's packages only (see [`Checks::list`]). It names
    /// none of the other packages' checks, so it is neither kept nor stored as the family's
    /// newest listing.
    Scoped,
}

/// A family's checks and where they came from.
#[derive(Clone, Debug)]
pub(crate) struct Listing {
    /// An edited-path or named-group listing is never kept as the family's inventory.
    pub partial: bool,
    pub checks: Vec<Arc<Listed>>,
    pub origin: Origin,
    /// What each package's compile units were observed to read, for a `nextest` family whose
    /// target directory could be read; `None` otherwise.
    pub reads: Option<Reads>,
}

impl Checks {
    /// The patterns a family's `list` can read: its inputs, those of every product it needs to
    /// list or run, every package's `package_inputs`, and the files its checks' digests are
    /// computed from (`digest_inputs`).
    pub(crate) fn listing_patterns(&self, family: &Family) -> Vec<InputPattern> {
        let manifest = &self.settings.manifest;
        let mut every = hash::input_patterns(family, manifest);
        let list_needs = family.list_needs.iter().flatten();
        for product in list_needs.filter_map(|n| manifest.products.get(n)) {
            every.extend(product.inputs.iter().cloned());
        }
        every.extend(family.package_inputs.values().flatten().cloned());
        every.extend(family.digest_inputs.iter().cloned());
        every
    }

    /// Listing-only files can change what the gate must discover. Leave the scope and keys
    /// of the old gate alone while these declarations roll out, and after a rollback.
    pub(super) fn scope_patterns(&self, ctx: &Context, family: &Family) -> Vec<InputPattern> {
        let mut patterns = self.listing_patterns(family);
        if ctx.config.gate.zero_extra_builds {
            patterns.extend(family.list_inputs.iter().cloned().map(InputPattern::Path));
        }
        patterns
    }

    /// The packages `crate-closure` stands for in a family's listing hash: every package of
    /// each workspace the family's other inputs reach into, with the packages they depend on.
    /// A workspace is reached when one of the family's paths lies in it (or holds it), when a
    /// `crate:` pattern names one of its packages, or when a product the family needs is built
    /// in it. In a workspace that holds packages under several products' directories, a path
    /// or package under one of those directories reaches only that directory's packages
    /// ([`inputs::CrateGraph::dir_packages`]), as the family's `list` selects only them. A
    /// family that reaches no workspace, or has a path pattern that starts with a wildcard,
    /// hashes every package, as before.
    ///
    /// A family's `list` enumerates the packages of its own workspaces, so a package in
    /// another workspace cannot change what it lists. Hashing every package made each change
    /// to Ignite's crates miss the kept listing of the game's Rust test families, which then
    /// built the game's tests only to list them again.
    pub(crate) fn closure_packages(
        &self,
        family: &Family,
        patterns: &[InputPattern],
        graph: &inputs::CrateGraph,
    ) -> Vec<String> {
        let every = || graph.packages.iter().map(|p| p.name.clone()).collect();
        let manifest = &self.settings.manifest;
        // The directories of products that hold part of a workspace shared with another
        // directory, each with its packages. A path or package in one of them reaches only
        // those packages, not the whole workspace.
        let parts: Vec<(&str, Vec<&inputs::Package>)> = manifest
            .products
            .values()
            .filter_map(|p| p.dir.as_deref())
            .map(|dir| (dir.trim_end_matches('/'), graph.dir_packages(dir)))
            .filter(|(_, selected)| !selected.outside.is_empty())
            .map(|(dir, selected)| (dir, selected.members))
            .collect();
        let part = |path: &str| {
            parts
                .iter()
                .filter(|(dir, _)| within(path, dir))
                .max_by_key(|(dir, _)| dir.len())
                .map(|(_, members)| members.iter().map(|p| p.name.as_str()))
        };
        let mut dirs: Vec<String> = Vec::new();
        let mut workspaces: BTreeSet<&str> = BTreeSet::new();
        let mut starts: BTreeSet<&str> = BTreeSet::new();
        for pattern in patterns {
            match pattern {
                InputPattern::CrateClosure => {}
                InputPattern::Crate(package)
                | InputPattern::CrateLib(package)
                | InputPattern::CrateBuild(package) => {
                    if let Some(found) = graph.packages.iter().find(|p| p.name == *package) {
                        match part(&found.dir) {
                            Some(members) => starts.extend(members),
                            None => {
                                workspaces.insert(found.workspace.as_str());
                            }
                        }
                    }
                }
                InputPattern::Path(text) => {
                    let literal = crate::build::literal_prefix(text);
                    if literal.is_empty() {
                        return every();
                    }
                    dirs.push(literal);
                }
            }
        }
        let products = family
            .needs
            .iter()
            .chain(family.list_needs.iter().flatten());
        dirs.extend(
            products
                .filter_map(|n| manifest.products.get(n))
                .filter_map(|p| p.dir.clone()),
        );
        for dir in &dirs {
            if let Some(members) = part(dir) {
                starts.extend(members);
                continue;
            }
            for package in &graph.packages {
                let workspace = package.workspace.as_str();
                if within(dir, workspace) || within(workspace, dir) {
                    workspaces.insert(workspace);
                }
            }
        }
        if workspaces.is_empty() && starts.is_empty() {
            return every();
        }
        let mut packages = BTreeSet::new();
        let reached = graph
            .packages
            .iter()
            .filter(|p| workspaces.contains(p.workspace.as_str()))
            .map(|p| p.name.as_str())
            .chain(starts);
        for package in reached {
            match inputs::closure(package, graph) {
                Ok(closure) => packages.extend(closure),
                Err(_) => {
                    packages.insert(package.to_owned());
                }
            }
        }
        packages.into_iter().collect()
    }

    /// The listing hash of each family given, from one reading of the tree. A family whose
    /// patterns cannot be resolved is left out, and is listed every time.
    pub(crate) fn listing_hashes(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        among: &[(&str, &Family)],
    ) -> HashMap<String, InputHash> {
        let mut resolved: Vec<(&str, &Family, Vec<String>, Option<String>)> = Vec::new();
        for &(name, family) in among {
            let listing = if !ctx.config.gate.zero_extra_builds || family.list_inputs.is_empty() {
                self.listing_patterns(family)
            } else {
                family.digest_inputs.clone()
            };
            let closure = self.closure_packages(family, &listing, &tree.graph);
            let targets = Self::external_targets_digest(family, &closure, &tree.graph);
            let patterns: Vec<InputPattern> = listing
                .into_iter()
                .flat_map(|pattern| match pattern {
                    InputPattern::CrateClosure => closure
                        .iter()
                        .map(|p| InputPattern::Crate(p.clone()))
                        .collect(),
                    other => vec![other],
                })
                .collect();
            if let Ok(paths) = inputs::resolve(&patterns, None, &tree.graph, &tree.tracked) {
                resolved.push((name, family, paths, targets));
            }
        }
        let every: BTreeSet<&String> = resolved.iter().flat_map(|(_, _, p, _)| p).collect();
        let every: Vec<String> = every.into_iter().cloned().collect();
        let ids = if every.is_empty() {
            Vec::new()
        } else if let Ok(ids) = inputs::object_ids(ctx.git.as_ref(), &tree.path, &every) {
            ids
        } else {
            return HashMap::new();
        };
        let ids: HashMap<String, _> = ids.into_iter().collect();
        let tip = among
            .iter()
            .any(|(_, family)| family.machine_relative)
            .then(|| self.trees.head(&tree.path).ok())
            .flatten();
        resolved
            .into_iter()
            .filter_map(|(name, family, paths, targets)| {
                let own: Vec<_> = paths
                    .iter()
                    .filter_map(|p| ids.get(p).map(|oid| (p.clone(), oid.clone())))
                    .collect();
                let own = Self::listing_ids(ctx, tree, family, own);
                let hash = if family.machine_relative {
                    // A foreign verifier needs an observation of the calibration at this tip.
                    self.hash_for(
                        family,
                        &own,
                        Some(tip.as_ref()?.as_str()),
                        Some(self.settings.os),
                    )
                } else if let Some(targets) = targets.as_deref() {
                    self.hash_for(family, &own, Some(targets), Some(self.settings.os))
                } else {
                    self.listing_hash(family, &own)
                };
                let hash = if !ctx.config.gate.zero_extra_builds || family.list_inputs.is_empty() {
                    hash
                } else {
                    Declared::read(self, tree, family, &[])?.key(&hash, "")
                };
                let hash = tree.signals.key(self, ctx, tree, name, family, hash);
                Some((name.to_owned(), hash))
            })
            .collect()
    }

    /// The kept listing of each family given that has one for the tree's inputs, with its key.
    pub(crate) fn kept_listings(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        among: &[(&str, &Family)],
    ) -> HashMap<String, (ListingKey, Arc<Kept>)> {
        self.kept_for(self.listing_hashes(ctx, tree, among))
    }

    /// The kept listing of each family in `hashes` that has one under its listing hash, with
    /// its key. Memory is asked first, then the local database and the hub, in one request for
    /// all the families memory lacks. The gate validates the sources and keys the checks
    /// before it asks for their cached verdicts.
    pub(crate) fn kept_for(
        &self,
        hashes: HashMap<String, InputHash>,
    ) -> HashMap<String, (ListingKey, Arc<Kept>)> {
        let mut found = HashMap::new();
        let mut asked = Vec::new();
        {
            let memory = self.listings.lock().unwrap_or_else(PoisonError::into_inner);
            let not_kept = self.not_kept.lock().unwrap_or_else(PoisonError::into_inner);
            for (name, hash) in hashes {
                let key = ListingKey { family: name, hash };
                if let Some(kept) = memory.get(&key) {
                    found.insert(key.family.clone(), (key, Arc::clone(kept)));
                } else if !not_kept.contains(&key) {
                    asked.push(key);
                }
            }
        }
        if asked.is_empty() {
            return found;
        }
        let answers = self.cache.listings(&asked);
        for (key, answer) in asked.into_iter().zip(answers) {
            let Some(mut kept) = answer
                .and_then(|text| serde_json::from_str::<Kept>(&text).ok())
                .filter(|kept| kept.reads.is_some() || !self.observes(&key.family))
            else {
                continue;
            };
            kept.checks = self.share_entries(&key.family, kept.checks);
            let kept = Arc::new(kept);
            let mut memory = self.listings.lock().unwrap_or_else(PoisonError::into_inner);
            remember(&mut memory, key.clone(), Arc::clone(&kept));
            found.insert(key.family.clone(), (key, kept));
        }
        found
    }

    /// The newest listing of `family` this machine keeps, whatever inputs it was made from. It
    /// may be out of date, so it only says which checks the family probably holds.
    pub(crate) fn latest_listing(&self, family: &str) -> Option<Kept> {
        let text = self.cache.latest_listing(family)?;
        serde_json::from_str(&text).ok()
    }

    /// Keeps a listing made here, in memory, locally and at the hub.
    pub(crate) fn keep(&self, key: ListingKey, kept: Kept) {
        let Ok(text) = serde_json::to_string(&kept) else {
            return;
        };
        let keep_previous = kept.checks.iter().any(|c| !c.inputs.is_empty());
        self.cache
            .store_listing_with_history(&key, &text, keep_previous);
        let mut memory = self.listings.lock().unwrap_or_else(PoisonError::into_inner);
        remember(&mut memory, key, Arc::new(kept));
    }

    /// Remembers a machine-relative listing made here, replacing the family's older one.
    pub(crate) fn keep_measured(&self, key: &ListingKey, kept: &Kept) {
        let mut own = self
            .own_measured
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        own.insert(key.family.clone(), (key.clone(), Arc::new(kept.clone())));
    }

    /// The machine-relative listing of `family` made here under `hash`, if it is the newest.
    pub(crate) fn own_measured(
        &self,
        family: &str,
        hash: &InputHash,
    ) -> Option<(ListingKey, Arc<Kept>)> {
        let own = self
            .own_measured
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        own.get(family)
            .filter(|(key, _)| key.hash == *hash)
            .map(|(key, kept)| (key.clone(), Arc::clone(kept)))
    }

    /// Stores, on this machine only, a listing that must not be kept for its inputs, such as one
    /// whose checks carry digests, so that [`Checks::latest_listing`] names its checks. Without
    /// it, `ignite test <word>` found no listing of such a family and listed it every time. Two
    /// such families whose `list` needs a large build were built and listed for a test of one
    /// card file, which took 274 s, 245 s of it listing families that held no such check.
    pub(crate) fn keep_names(&self, family: &str, kept: &Kept) {
        if let Ok(text) = serde_json::to_string(kept) {
            self.cache.store_unkept_listing(family, &text);
        }
    }

    /// Forgets a kept listing that turned out not to hold for a tree, so the next tree with
    /// the same listing hash is not offered it from memory.
    pub(crate) fn forget(&self, key: &ListingKey) {
        let mut memory = self.listings.lock().unwrap_or_else(PoisonError::into_inner);
        memory.remove(key);
        let mut own = self
            .own_measured
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        own.retain(|_, (held, _)| held != key);
    }

    /// `Checks::list` for one caller. The family's checks: `kept` when there is a kept
    /// listing, or else a new listing, to be kept under `key` if it may be. `Err` holds the output of the last failed try.
    ///
    /// With `scope`, a `nextest` family whose `list` says `{packages}` is built and listed for
    /// those packages only, unless building them alone would build the whole workspace anyway
    /// ([`ignite_core::traits::Builds::selected`]). A Rust test family's listing builds every
    /// test binary it lists, so after a change to one card file a listing of the whole
    /// workspace's tests recompiled 35 crates, 33 s alone and 77 s beside other builds, to run
    /// one test of one package.
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    fn list_alone(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        family: &Family,
        options: &RunOptions,
        run: &mut CheckRun,
        key: Option<ListingKey>,
        kept: Option<(ListingKey, Arc<Kept>)>,
        scope: Option<&[String]>,
    ) -> std::result::Result<Listing, ListError> {
        let selection = selected::Selection::new(family, scope, key.as_ref());
        let gate_subset = tree.gate_paths.get(name).is_some();
        // The kept listing of the edited files alone lacks the groups asked for beside them.
        let selects =
            |(key, _): &(ListingKey, _)| selection.as_ref().is_some_and(|s| s.key == *key);
        let kept = kept.filter(|kept| !gate_subset || selection.is_none() || selects(kept));
        // A listing without digests says too little to be the family's inventory.
        let names_alone = family.lists_names_alone();
        let selected = kept.as_ref().map_or(selection.is_some(), selects);
        let partial = gate_subset || names_alone || selected;
        if let Some((key, kept)) = kept.or_else(|| selection.as_ref()?.cached(self)) {
            run.listings_kept += 1;
            if !partial {
                self.note_listed(name, &kept.checks);
            }
            return Ok(Listing {
                partial,
                checks: kept.checks.clone(),
                origin: Origin::Kept {
                    key,
                    sources: kept.sources.clone(),
                },
                reads: kept.reads.clone(),
            });
        }
        let _listing = crate::steps::listing(name, tree.id.as_str());
        let _charged = crate::steps::listing_family(name);
        // `list` may read what a product builds, so it waits for the products it needs.
        let needs = family.list_needs.as_ref().unwrap_or(&family.needs);
        let packages = match scope {
            Some(packages) if Self::lists_packages(family) => {
                Self::selected(ctx, tree, family, packages)
            }
            _ => Vec::new(),
        };
        let scoped = !packages.is_empty();
        let key =
            key.filter(|_| !scoped && (!family.machine_relative || options.class == Class::Tip));
        let who = execute::build_for(options, Some(name));
        let holding = Stopwatch::start(ctx);
        let mut preparing_s = 0.0;
        let access = self.product_access(&ctx.config.checks, family, needs);
        if options.class == Class::Tip {
            self.wait_for_turn(ctx, tree, name, needs, &packages);
        }
        if options.class == Class::Tip && access.reads_directories() {
            if tree.listing_expired(ctx) {
                return Err(ListError::Deadline);
            }
            // The builds waited for may clean the tree, so its products are made current below.
            let built = self.build_products(ctx, tree, needs, &packages, &who, run);
            built.map_err(|(product, output)| ListError::Build(product, Some(output)))?;
            self.let_builds_go_first(ctx, tree, &access);
        }
        let mut products = super::holds::hold_build_products(
            &tree.path,
            needs,
            &access,
            &|| ctx.git.tree_id(&tree.path).ok(),
            &|| tree.listing_expired(ctx) || crate::steps::stop_requested(),
            &|| super::products::all_current(ctx, tree, needs, &packages),
            || {
                if tree.listing_expired(ctx) {
                    return Err(ListError::Deadline);
                }
                let preparing = Stopwatch::start(ctx);
                let built = self.build_products(ctx, tree, needs, &packages, &who, run);
                preparing_s += preparing.seconds(ctx);
                built.map_err(|(product, output)| ListError::Build(product, Some(output)))
            },
            |error| {
                if tree.listing_expired(ctx) {
                    ListError::Deadline
                } else {
                    ListError::Build(format!("cannot prepare build outputs: {error}"), None)
                }
            },
        )?;
        self.built_for(&tree.id, name);
        if let Some(products) = &mut products {
            products.record(&tree.path, name, || tree.files(ctx));
        }
        run.slow_for(
            format!("waiting for other commands in the tree to list {name}"),
            holding.seconds(ctx) - preparing_s,
        );
        // A shared build can finish after the train stops needing this list.
        if tree.listing_expired(ctx) {
            return Err(ListError::Deadline);
        }
        let (mut args, cwd) = match family.adapter {
            Adapter::Jsonl => (
                adapters::words(family.list.as_deref().unwrap_or_default()),
                tree.path.clone(),
            ),
            Adapter::Nextest => (
                adapters::nextest_list_command(
                    family.list.as_deref(),
                    &packages,
                    &self.nextest_exclude(family, &tree.graph),
                ),
                self.nextest_dir(tree, family),
            ),
        };
        tree.select_test_args(name, &packages, &mut args);
        let mut output = PathBuf::new();
        let mut time = ListingTime {
            family: name.to_owned(),
            ..ListingTime::default()
        };
        let mut groups = selection
            .as_ref()
            .and_then(|s| s.resolve(self, ctx, tree, family, options, &mut time));
        // Without the groups beside the edited files, a train would take the witnesses it asked
        // for as deleted. Listing the whole family instead would hold up the train.
        let needs_groups = options.class == Class::Tip
            && selection.is_some()
            && (gate_subset || tree.gate_paths.names_groups(name));
        if needs_groups && groups.is_none() {
            run.listings.push(time);
            return Err(ListError::Output(output));
        }
        // The tree has none of the groups named, and no arguments would list the whole family.
        if groups.as_ref().is_some_and(Vec::is_empty) && !gate_subset {
            run.listings.push(time);
            return Ok(Listing {
                partial: true,
                checks: Vec::new(),
                origin: Origin::Scoped,
                reads: None,
            });
        }
        // The tries run in a closure so that their time is recorded however the listing ends.
        let listing = (|| {
            let mut failures = failures::Attempts::default();
            let train = options.class == Class::Tip && ctx.config.effective_train().is_some();
            // If the targeted command fails, give the full list its normal retries.
            for _ in 0..TRIES + u32::from(groups.is_some()) {
                let selected = if needs_groups {
                    groups.clone()
                } else {
                    groups.take()
                };
                // A gate that asked for some groups does not fall back to the whole family. One
                // that asked for the whole, to confirm which checks were deleted, gets it.
                let refused = || {
                    self.cannot_list_whole(ctx, name, family)
                        || selection.is_some() && self.leaves_whole(ctx, name, family, options)
                };
                if selected.is_none() && !gate_subset && refused() {
                    return Err(ListError::Whole);
                }
                let mut command = args.clone();
                if let Some(groups) = &selected {
                    command.extend_from_slice(groups);
                }
                let mut env = base_env(ctx);
                if let Some(path) = tree.signals.path(name) {
                    env.push(("IGNITE_STAGE_HISTORY".into(), path));
                }
                if let Some(paths) = tree.gate_paths.get(name) {
                    env.push(("IGNITE_GATE_PATHS".to_owned(), paths.clone()));
                }
                // A Cargo command records its compiles, so the `listed` line can say how much of
                // the listing went to compiling.
                if family.adapter == Adapter::Nextest {
                    env.extend(self.unit_recording_env());
                }
                if tree.listing_expired(ctx) {
                    return Err(ListError::Deadline);
                }
                let (result, span) = self.launch(
                    ctx,
                    tree,
                    name,
                    family,
                    execute::LIST,
                    command,
                    &cwd,
                    env,
                    options,
                );
                time.add_try(&result, span, ctx.clock.now().millis());
                output.clone_from(&result.output);
                if result.exit != Some(0) {
                    let _ = crate::supervise::keep(&result.output);
                    if train && failures.repeated(selected.is_some(), &output) {
                        run.repeated_listings.insert(name.to_owned());
                        break;
                    }
                    if result.hung {
                        // A hung command hangs again.
                        break;
                    }
                    continue;
                }
                let Ok(text) = fs::read_to_string(&result.output) else {
                    continue;
                };
                let listed = match family.adapter {
                    Adapter::Jsonl => Some(adapters::jsonl_list(&text, name)),
                    Adapter::Nextest => adapters::nextest_list(&text, name),
                };
                // A package selection can contain only libraries without test harnesses.
                // A whole nextest family must still list checks, even if its command exits 0.
                let Some(mut listed) = listed.filter(|listed| {
                    scoped
                        || gate_subset
                        || selected.is_some()
                        || !listed.is_empty()
                        || !self.cannot_be_empty(name, family)
                }) else {
                    let _ = crate::supervise::keep(&result.output);
                    if train && failures.repeated(selected.is_some(), &output) {
                        run.repeated_listings.insert(name.to_owned());
                        break;
                    }
                    continue;
                };
                let partial = gate_subset || names_alone || selected.is_some();
                if !partial {
                    self.note_listed(name, &listed);
                }
                if ctx.config.family_shares() && family.adapter == Adapter::Nextest {
                    super::prepare::retirement::identify(tree, &mut listed);
                }
                if family.stage_history {
                    tree.signals.mark_witnesses(name, &mut listed);
                }
                refuse_undeclared_inputs(&mut listed, family);
                if family.machine_relative {
                    for check in &mut listed {
                        if let Some(digest) = check.digest.as_deref().filter(|d| !d.is_empty()) {
                            check.digest = Some(
                                serde_json::json!([ctx.machine, self.settings.toolchain, digest])
                                    .to_string(),
                            );
                        } else if check.refused.is_none() {
                            check.refused = Some(format!("{}{NO_CALIBRATION_DIGEST}", check.check));
                        }
                    }
                }
                let digests_from_files = !family.digest_inputs.is_empty();
                let keepable = !listed.is_empty()
                    && listed.iter().all(|l| l.refused.is_none())
                    && (family.machine_relative
                        || listed
                            .iter()
                            .all(|l| l.digest.is_none() || digests_from_files));
                let key = if selected.is_some() {
                    selection.map(|s| s.key)
                } else {
                    key
                };
                let key = key.filter(|key| {
                    if !keepable {
                        let mut not_kept =
                            self.not_kept.lock().unwrap_or_else(PoisonError::into_inner);
                        not_kept.insert(key.clone());
                    }
                    keepable
                });
                // `cargo nextest list` has just compiled every test binary it listed, so the
                // dep-info of every unit they use is current, and the Cargo messages it forwarded
                // name the build scripts that build used.
                let reads = (family.adapter == Adapter::Nextest)
                    .then(|| self.target_dir(family))
                    .flatten()
                    .and_then(|target| {
                        let scripts = observed::current_scripts(&text);
                        observed::observe(
                            &tree.path,
                            &target,
                            &tree.graph,
                            &tree.tracked,
                            scripts.as_ref(),
                        )
                    });
                let origin = if scoped {
                    Origin::Scoped
                } else {
                    Origin::Made { key }
                };
                return Ok(Listing {
                    partial,
                    checks: self.share_entries(name, listed.into_iter().map(Arc::new).collect()),
                    origin,
                    reads,
                });
            }
            Err(ListError::Output(output))
        })();
        let shared = if family.resources.is_empty() || family.list_without_resources {
            String::new()
        } else {
            format!(" or {}", family.resources.join(", "))
        };
        run.slow_for(
            format!("waiting for cores{shared} to list {name}"),
            time.queued_s,
        );
        run.listings.push(time);
        listing
    }

    /// Whether the family's listings carry observed reads: a `nextest` family whose target
    /// directory is known.
    pub(crate) fn observes(&self, name: &str) -> bool {
        self.settings
            .manifest
            .families
            .get(name)
            .is_some_and(|declared| {
                declared.family.adapter == Adapter::Nextest
                    && self.target_dir(&declared.family).is_some()
            })
    }

    /// The target directory of a `nextest` family's builds, relative to the checkout's root:
    /// the first output of the first product it needs.
    pub(crate) fn target_dir(&self, family: &Family) -> Option<String> {
        let product = self.settings.manifest.products.get(family.needs.first()?)?;
        product.outputs.first().cloned()
    }

    /// Whether the family's `list` can list some of its packages: a `nextest` family whose
    /// `list` says `{packages}`.
    pub(crate) fn lists_packages(family: &Family) -> bool {
        family.adapter == Adapter::Nextest
            && family
                .list
                .as_deref()
                .is_some_and(|list| list.split_whitespace().any(|w| w == "{packages}"))
    }

    /// Remembers that `name` has listed checks, if it has, so a later empty listing of it is
    /// taken for a broken `list` command.
    pub(super) fn note_listed<L>(&self, name: &str, listed: &[L]) {
        if !listed.is_empty() {
            let mut seen = self
                .listed_before
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            seen.insert(name.to_owned());
        }
    }

    /// Whether a whole listing of `family` must have checks. A Rust test family always must, and
    /// so must a listing by name alone, whose checks the change is known to touch.
    /// Other families must once they have listed checks.
    fn cannot_be_empty(&self, name: &str, family: &Family) -> bool {
        family.adapter == Adapter::Nextest
            || family.machine_relative
            || family.lists_names_alone()
            || self
                .listed_before
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .contains(name)
    }
}

/// Whether `path` is `dir` or lies below it; every path lies in the checkout's root, `""`.
fn within(path: &str, dir: &str) -> bool {
    dir.is_empty()
        || path == dir
        || path
            .strip_prefix(dir)
            .is_some_and(|rest| rest.starts_with('/'))
}
