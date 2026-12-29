//! Gate and named tests can list a subset without publishing it as a family inventory.
//! Its key includes both the ordinary listing inputs and the selected paths and contents
//! or test groups.
//!
//! A tip round or a landing retry can run in another process. Keep deterministic
//! partial listings on this machine, separate from each family's inventory.
//! A recheck of a failed check can use an edited-file listing that names it.
//! It cannot infer that a check is missing from a partial listing.
use super::super::{OpenTree, RunOptions, named::group_scopes_within, scope::GateChanges};
use super::{
    Adapter, Arc, BTreeMap, BTreeSet, Checks, Class, Family, HashMap, InputHash, Kept, Listing,
    ListingKey, Origin, PoisonError, fs, hash, inputs, remember,
};
use crate::server::Context;
use crate::tip::Narrowed;
use ignite_core::ids::CheckName;
use ignite_core::manifest::Stage;
use ignite_core::protocol::hub::VerdictKey;
use std::collections::HashSet;
use std::path::Path;
use std::sync::Mutex;

/// The most bytes of paths a gate passes to a `list` command. A larger change lists the family
/// as if no path were chosen.
const GATE_BYTES: usize = 16_384;

/// The most bytes of paths a tip round passes, about 2,600 card files: many landings
/// can arrive between two whole listings. Linux allows 128 KiB for one variable.
const SWEEP_BYTES: usize = 120_000;

/// Listing keys read for a gate's scope and verified by its final source snapshot.
#[derive(Default)]
pub(in crate::checks) struct CandidateListings(Mutex<Option<CandidateSnapshot>>);

struct CandidateSnapshot {
    tree: VerdictKey,
    toolchain: String,
    hashes: HashMap<String, InputHash>,
}

impl CandidateListings {
    fn at(&self, tree: &VerdictKey, toolchain: &str) -> HashMap<String, InputHash> {
        let previous = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        previous
            .as_ref()
            .filter(|previous| previous.tree == *tree && previous.toolchain == toolchain)
            .map_or_else(HashMap::new, |previous| previous.hashes.clone())
    }

    fn remember(&self, tree: &VerdictKey, toolchain: &str, hashes: HashMap<String, InputHash>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(CandidateSnapshot {
            tree: tree.clone(),
            toolchain: toolchain.to_owned(),
            hashes,
        });
    }
}

fn candidate_listing(family: &Family) -> bool {
    family.stage == Stage::Tip
        && family.adapter == Adapter::Jsonl
        && !family.list_inputs.is_empty()
        && !family.stage_history
        && !family.machine_relative
}

impl Checks {
    pub(in crate::checks) fn reuse_candidate_scope(
        &self,
        tree: &mut OpenTree,
        options: &RunOptions,
        snapshot: Option<&VerdictKey>,
    ) {
        tree.gate_paths.candidate_hashes = snapshot
            .zip(tree.signals.history.as_deref())
            .filter(|_| options.class == Class::Land && !options.rerun)
            .map_or_else(HashMap::new, |(snapshot, history)| {
                history
                    .candidate_listings
                    .at(snapshot, &self.settings.toolchain)
            });
    }

    /// Called only after the gate verified the original snapshot against the final tree.
    pub(in crate::checks) fn remember_candidate_scope(
        &self,
        tree: &mut OpenTree,
        options: &RunOptions,
        snapshot: Option<&VerdictKey>,
    ) {
        if options.class == Class::Land
            && !options.rerun
            && let Some((snapshot, history)) = snapshot.zip(tree.signals.history.as_deref())
        {
            history.candidate_listings.remember(
                snapshot,
                &self.settings.toolchain,
                std::mem::take(&mut tree.gate_paths.candidate_hashes),
            );
        }
    }

    /// A retry on the same verified tree can reuse candidate discovery keys. Scoping still
    /// reads the listings under those keys and applies the current repair and deletion rules.
    /// Preparation independently checks the inputs of any family the gate will actually run.
    pub(in crate::checks) fn gate_listing_hashes(
        &self,
        ctx: &Context,
        tree: &mut OpenTree,
        among: &[(&str, &Family)],
    ) -> HashMap<String, InputHash> {
        let previous = std::mem::take(&mut tree.gate_paths.candidate_hashes);
        let mut hashes = HashMap::new();
        let unknown: Vec<_> = among
            .iter()
            .copied()
            .filter(|(name, family)| {
                if candidate_listing(family)
                    && let Some(hash) = previous.get(*name)
                {
                    hashes.insert((*name).to_owned(), hash.clone());
                    false
                } else {
                    true
                }
            })
            .collect();
        hashes.extend(self.listing_hashes(ctx, tree, &unknown));
        tree.gate_paths.candidate_hashes = among
            .iter()
            .filter(|(_, family)| candidate_listing(family))
            .filter_map(|(name, _)| Some(((*name).to_owned(), hashes.get(*name)?.clone())))
            .collect();
        hashes
    }
}

/// The families listed only for some files, each with those files and the hash of their contents.
#[derive(Default)]
pub(in crate::checks) struct GatePaths {
    paths: BTreeMap<String, (String, InputHash)>,
    /// Lookup only. A miss must still list the family as a named run would.
    recheck: BTreeMap<String, (String, InputHash)>,
    /// Only a selection bound to a known base can outlive a landing process.
    bound: bool,
    /// The candidate listings considered while finding the gate's scope.
    candidate_hashes: HashMap<String, InputHash>,
    /// The families of which a tip round lists nothing, because no file of theirs was edited.
    nothing: BTreeSet<String>,
    /// The groups a train's round lists beside the edited files, for the checks it must name.
    groups: BTreeMap<String, Vec<String>>,
}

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
        if options.class == Class::Land {
            tree.gate_paths.bound = self.bind_gate_paths(ctx, tree, among).is_some();
        }
    }

    /// A repair can change the head without changing the files an adapter lists.
    /// Bind the selection to the merge base and the family declaration instead.
    fn bind_gate_paths(
        &self,
        ctx: &Context,
        tree: &mut OpenTree,
        among: &[(&str, &Family)],
    ) -> Option<()> {
        if !among
            .iter()
            .any(|(name, family)| repairable(family) && tree.gate_paths.get(name).is_some())
        {
            return None;
        }
        let head = self.trees.head(&tree.path).ok()?;
        let tip = ctx.git.known_tip(&ctx.config.repository.staging).ok()?;
        let base = ctx.git.merge_base(&tree.path, &head, &tip).ok()?;
        for &(name, family) in among {
            if repairable(family)
                && let Some((_, contents)) = tree.gate_paths.paths.get_mut(name)
            {
                let settings = serde_json::to_string(family).ok()?;
                *contents = hash::listing_key(contents, base.as_str(), &settings, None, None);
            }
        }
        Some(())
    }

    /// A failed check may have come from the gate's edited files. Reconstruct that
    /// selection without narrowing the command that will run if the lookup misses.
    pub(in crate::checks) fn recheck_paths(
        &self,
        ctx: &Context,
        tree: &mut OpenTree,
        among: &[(&str, &Family)],
        changes: &GateChanges<'_>,
        options: &RunOptions,
    ) {
        if options.class != Class::Land
            || options.rerun
            || !ctx.config.gate.zero_extra_builds
            || !changes.deleted.is_empty()
        {
            return;
        }
        let mut eligible: Vec<_> = among
            .iter()
            .copied()
            .filter(|(_, family)| repairable(family))
            .collect();
        if !eligible.is_empty() {
            self.select_gate_paths(ctx, tree, &mut eligible, changes, &BTreeSet::new(), options);
            let paths = std::mem::take(&mut tree.gate_paths.paths);
            if tree.gate_paths.bound {
                tree.gate_paths.recheck = paths;
            }
        }
    }

    /// Only a positive match can answer a named check. Absence from a partial
    /// listing proves nothing. Preparation still validates all listed sources
    /// and keys the requested checks against this attempt's tree.
    pub(in crate::checks) fn recheck_listing(
        &self,
        tree: &OpenTree,
        key: Option<&ListingKey>,
        only: Option<&HashSet<CheckName>>,
    ) -> Option<Listing> {
        let only = only?;
        let key = key?;
        let (paths, contents) = tree.gate_paths.recheck.get(&key.family)?;
        let mut key = key.clone();
        key.hash = path_key(&key.hash, paths, contents);
        let kept = self.read_narrowed(&key)?;
        let mut wanted: HashSet<_> = only
            .iter()
            .filter(|check| check.family() == key.family)
            .collect();
        for listed in &kept.checks {
            wanted.remove(&listed.check);
        }
        wanted.is_empty().then(|| Listing {
            partial: true,
            checks: kept.checks.clone(),
            origin: Origin::Kept {
                key,
                sources: kept.sources.clone(),
            },
            reads: None,
        })
    }

    /// Chooses what a tip round lists of each family in `narrowed`: the files among its paths
    /// that the family can list alone, and the groups of the checks in the tree's `required`
    /// signals when the round must name those, or nothing when there is neither. A family with a
    /// listing kept for the tree's inputs is left to be answered from it, whole. So is one whose
    /// required checks name no groups that can be listed alone.
    pub(in crate::checks) fn select_edited(
        &self,
        ctx: &Context,
        tree: &mut OpenTree,
        narrowed: Narrowed<'_>,
        includes: impl Fn(&str, &Family) -> bool,
    ) {
        tree.gate_paths.clear();
        for (name, family) in self.settings.manifest.families.iter().filter_map(|(n, d)| {
            let costly =
                d.family.list_cpu_seconds.is_some() && !d.family.gate_list_paths.is_empty();
            (costly && includes(n, &d.family)).then_some((n.as_str(), &d.family))
        }) {
            let Some(paths) = narrowed.edited.get(name) else {
                continue;
            };
            if self.keeps_whole(ctx, tree, name, family) {
                continue;
            }
            // A check without a group, such as `<family>:listing`, is in no listing.
            let required: Vec<&str> = tree
                .signals
                .required
                .iter()
                .filter(|check| {
                    narrowed.required && check.family() == name && check.as_str().contains('/')
                })
                .map(CheckName::as_str)
                .collect();
            if !required.is_empty() {
                let mut scopes = group_scopes_within(self, &required, SWEEP_BYTES);
                let Some(groups) = scopes.remove(name) else {
                    continue;
                };
                tree.gate_paths.groups.insert(name.to_owned(), groups);
            }
            let paths: BTreeSet<&str> = paths
                .iter()
                .map(String::as_str)
                .filter(|path| {
                    let mut patterns = family.gate_list_paths.iter();
                    patterns.any(|pattern| inputs::path_matches(pattern, path))
                })
                // A deleted card has nothing to list.
                .filter(|path| tree.path.join(path).is_file())
                .collect();
            let chosen = !paths.is_empty()
                && tree
                    .gate_paths
                    .choose(name, &paths, &tree.path, SWEEP_BYTES);
            if !chosen {
                if !paths.is_empty() {
                    eprintln!(
                        "ignite: {} edited files of {name} wait for its next whole listing",
                        paths.len()
                    );
                }
                if !tree.gate_paths.groups.contains_key(name) {
                    tree.gate_paths.nothing.insert(name.to_owned());
                }
            }
        }
    }

    /// Whether a whole listing of `family` is kept that holds for `tree`.
    fn keeps_whole(&self, ctx: &Context, tree: &OpenTree, name: &str, family: &Family) -> bool {
        let Some((key, kept)) = self
            .kept_listings(ctx, tree, &[(name, family)])
            .remove(name)
        else {
            return false;
        };
        let listing = Listing {
            partial: false,
            checks: kept.checks.clone(),
            origin: Origin::Kept {
                key,
                sources: kept.sources.clone(),
            },
            reads: kept.reads.clone(),
        };
        let none = HashSet::new();
        let (_, _, sources) = self.key_listing(ctx, tree, (name, family), &listing, Some(&none));
        sources.as_ref() == Some(&kept.sources)
    }

    /// Forgets the listing of the groups `scope`, so that a tree whose files changed under the
    /// same key lists them again.
    pub(in crate::checks) fn forget_groups(
        &self,
        family: &Family,
        scope: Option<&[String]>,
        key: Option<&ListingKey>,
    ) {
        if let Some(selection) = Selection::new(family, scope, key) {
            self.forget(&selection.key);
        }
    }
}

fn path_key(base: &InputHash, paths: &str, contents: &InputHash) -> InputHash {
    hash::listing_key(base, "partial gate discovery", paths, Some(contents), None)
}

impl GatePaths {
    pub(in crate::checks) fn clear(&mut self) {
        self.paths.clear();
        self.recheck.clear();
        self.bound = false;
        self.nothing.clear();
        self.groups.clear();
    }

    /// Whether a train's round lists groups of `name` for the checks it must name.
    pub(in crate::checks) fn names_groups(&self, name: &str) -> bool {
        self.groups.contains_key(name)
    }

    /// The groups to list of some families beside the edited files.
    pub(in crate::checks) fn groups(&self) -> &BTreeMap<String, Vec<String>> {
        &self.groups
    }

    /// Whether a tip round lists nothing of `name`.
    pub(in crate::checks) fn lists_nothing(&self, name: &str) -> bool {
        self.nothing.contains(name)
    }

    /// Every family that is not listed whole.
    pub(in crate::checks) fn partial(&self) -> BTreeSet<String> {
        let listed = self.paths.keys().chain(self.groups.keys());
        listed.chain(&self.nothing).cloned().collect()
    }

    /// Lists `name` for `paths` alone. False when they take more than `limit` bytes or cannot be
    /// read.
    fn choose(&mut self, name: &str, paths: &BTreeSet<&str>, root: &Path, limit: usize) -> bool {
        let Ok(json) = serde_json::to_string(paths) else {
            return false;
        };
        if json.len() > limit {
            return false;
        }
        let contents = hash::listing_contents(paths, |path| {
            let file = root.join(path);
            if !fs::symlink_metadata(&file).ok()?.is_file() {
                return None;
            }
            fs::read(file).ok()
        });
        let Some(contents) = contents else {
            return false;
        };
        self.paths.insert(name.to_owned(), (json, contents));
        true
    }

    pub(in crate::checks) fn get(&self, name: &str) -> Option<&String> {
        self.paths.get(name).map(|(paths, _)| paths)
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
            // Large changes and unreadable paths use normal full discovery, or leave a family
            // that is never listed whole here to tip verification.
            self.choose(name, &paths, root, GATE_BYTES);
            true
        });
    }

    pub(in crate::checks) fn key(&self, hashes: &mut HashMap<String, InputHash>) {
        for (name, (paths, contents)) in &self.paths {
            if let Some(base) = hashes.get_mut(name) {
                *base = path_key(base, paths, contents);
            }
        }
    }
}

impl Checks {
    /// Finds the listings that an earlier round on this machine made of the same edited files and
    /// groups, for exactly the same inputs, and adds them to `kept`. The caller checks the files
    /// that the listed checks name before it uses one, as for any kept listing.
    pub(in crate::checks) fn kept_narrowed(
        &self,
        tree: &OpenTree,
        among: &[(&str, &Family)],
        hashes: &HashMap<String, InputHash>,
        scopes: &BTreeMap<String, Vec<String>>,
        options: &RunOptions,
        kept: &mut HashMap<String, (ListingKey, Arc<Kept>)>,
    ) {
        for &(name, family) in among {
            if !stores_narrowed(tree, name, family, options) {
                continue;
            }
            let Some(hash) = hashes.get(name) else {
                continue;
            };
            let base = ListingKey {
                family: name.to_owned(),
                hash: hash.clone(),
            };
            let scope = scopes.get(name).map(Vec::as_slice);
            let key = Selection::new(family, scope, Some(&base)).map_or(base, |s| s.key);
            if let Some(found) = self.read_narrowed(&key) {
                kept.insert(name.to_owned(), (key, found));
            }
        }
    }

    fn read_narrowed(&self, key: &ListingKey) -> Option<Arc<Kept>> {
        let remembered = {
            let memory = self.listings.lock().unwrap_or_else(PoisonError::into_inner);
            memory.get(key).cloned()
        };
        remembered.or_else(|| {
            let text = self.cache.narrowed_listing(key)?;
            let mut stored: Kept = serde_json::from_str(&text).ok()?;
            stored.checks = self.share_entries(&key.family, stored.checks);
            Some(Arc::new(stored))
        })
    }

    pub(in crate::checks) fn keep_partial(
        &self,
        tree: &OpenTree,
        family: &Family,
        options: &RunOptions,
        key: ListingKey,
        kept: Kept,
    ) {
        if stores_narrowed(tree, &key.family, family, options)
            && let Ok(text) = serde_json::to_string(&kept)
        {
            self.cache.store_narrowed_listing(&key, &text);
        }
        let mut memory = self.listings.lock().unwrap_or_else(PoisonError::into_inner);
        remember(&mut memory, key, Arc::new(kept));
    }
}

/// A replay reevaluates both sides of a change. A sampled listing depends on
/// live history. Neither is evidence for a later repair.
fn repairable(family: &Family) -> bool {
    family.adapter == Adapter::Jsonl
        && !family.gate_list_paths.is_empty()
        && !family.machine_relative
        && !family.stage_history
        && !family.gate_inputs_run_on_replay
}

/// Whether this run stores its narrowed listing locally. A `nextest`
/// listing depends on the build it was read from, and a machine-relative one on a calibration.
fn stores_narrowed(tree: &OpenTree, name: &str, family: &Family, options: &RunOptions) -> bool {
    if options.class == Class::Land {
        return !options.rerun
            && tree.gate_paths.bound
            && tree.gate_paths.get(name).is_some()
            && repairable(family);
    }
    let narrowed = tree.gate_paths.get(name).is_some() || tree.gate_paths.names_groups(name);
    options.class == Class::Tip
        && narrowed
        && family.adapter == Adapter::Jsonl
        && !family.machine_relative
}

/// The cheap index must include every first path component, including groups
/// that the adapter cannot list separately. A stale listing cannot tell us
/// whether a new group shares a prefix with the one the author named.
#[derive(serde::Deserialize)]
pub(super) struct Groups {
    groups: Vec<String>,
    reserved: Vec<String>,
}

impl Groups {
    /// Whether the tree certainly has no check named `check`: the name starts with a group that
    /// the index neither holds nor leaves to the whole listing.
    pub(super) fn lacks(&self, check: &ignite_core::ids::CheckName) -> bool {
        let name = check.as_str().split_once(':').map_or("", |(_, name)| name);
        name.split_once('/').is_some_and(|(group, _)| {
            !(self.groups.iter().chain(&self.reserved)).any(|known| known == group)
        })
    }

    /// The groups `requested` names, or `None` when only the whole listing can tell. With
    /// `skip_absent`, a group named in full that the tree does not have is left out: a culprit
    /// search asks for a card's checks at commits from before the card, and a misspelled name
    /// would otherwise list the whole of a costly family.
    fn select(self, requested: &[String], skip_absent: bool) -> Option<Vec<String>> {
        let mut wanted = BTreeSet::new();
        for word in requested {
            let group = word.trim_end_matches('/');
            let matches = |candidate: &String| {
                candidate == group || (!word.ends_with('/') && candidate.starts_with(group))
            };
            if self.reserved.iter().any(matches) {
                return None;
            }
            if skip_absent && word.ends_with('/') && !self.groups.iter().any(matches) {
                continue;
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
        // A name the tree lacks must not turn into a listing of every group of a costly family.
        let skip_absent = options.class == Class::Tip || family.list_cpu_seconds.is_some();
        groups.select(self.requested, skip_absent)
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
            let holds = changed.iter().any(|path| package.contains_path(path));
            if holds && workspaces.contains(package.workspace.as_str()) {
                scope.insert(package.name.clone());
            }
        }
        scope.into_iter().collect()
    }
}
