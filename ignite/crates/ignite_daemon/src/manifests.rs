//! The check manifests: those of the tree a command runs in, and those the long-running daemon
//! holds for the work that has no tree.
//!
//! A command reads the families and products it uses from the tree it runs in ([`in_tree`]): a
//! ticket tree's working directory for `ignite test` and `ignite check`, and the rebased commit
//! checked out in a landing tree for a landing's gate. That is the only manifest that matches
//! the sources being checked. The main checkout's manifests, which verb processes read when they
//! start, and the daemon's, which follow `master`, can be older or newer than the tree, and a
//! command built from them runs other commands than the tree's own (a `cargo nextest` profile
//! the tree's code does not have, or a product built with other arguments than the family that
//! reads it lists with). The check runner opens every tree with the tree's manifests (see
//! `crate::checks::Checks::open`), and the build manager reads a product from the tree it builds
//! in (see `crate::build`). Which families this machine runs comes from the tree too, from its
//! `ignite.toml` ([`machine_families`]).
//!
//! The daemon keeps its own copy for what has no tree: which directories a tree reset keeps,
//! what is prebuilt, the exploration families its idle loop chooses from, and a tree that holds
//! no manifest directory. A change to the manifests builds no release and restarts no daemon
//! (see [`crate::update::scope::ignite_change`]), so those components hold a [`Live`] value, and
//! the main loop calls [`Reload::run`] after fast-forwarding the checkout, so the daemon reads
//! the updated manifests without waiting for a restart.

use std::collections::BTreeSet;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError, RwLock};

use ignite_core::config::{Config, Machine, Repository};
use ignite_core::ids::Commit;
use ignite_core::manifest::Manifest;
use ignite_core::protocol::hub::RunStage;
use ignite_core::traits::Git;

use crate::trees::Trees;

/// A value shared by every clone, which [`Live::set`] replaces for all of them. A reader takes
/// the current value with [`Live::get`] and keeps it for the rest of its work, so it never sees
/// half of an old manifest and half of a new one.
pub struct Live<T> {
    value: Arc<RwLock<Arc<T>>>,
}

/// The check manifests, replaced when those in the main checkout change.
pub type LiveManifest = Live<Manifest>;

impl<T> Live<T> {
    pub fn new(value: T) -> Live<T> {
        Live {
            value: Arc::new(RwLock::new(Arc::new(value))),
        }
    }

    /// The current value.
    pub fn get(&self) -> Arc<T> {
        self.value
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Replaces the value for every clone.
    pub fn set(&self, value: T) {
        *self.value.write().unwrap_or_else(PoisonError::into_inner) = Arc::new(value);
    }
}

impl<T> Clone for Live<T> {
    fn clone(&self) -> Live<T> {
        Live {
            value: self.value.clone(),
        }
    }
}

impl<T> From<T> for Live<T> {
    fn from(value: T) -> Live<T> {
        Live::new(value)
    }
}

impl<T: fmt::Debug> fmt::Debug for Live<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.get().fmt(f)
    }
}

/// Two values are equal when their current values are.
impl<T: PartialEq> PartialEq for Live<T> {
    fn eq(&self, other: &Live<T>) -> bool {
        *self.get() == *other.get()
    }
}

impl<T: Eq> Eq for Live<T> {}

/// Every `*.toml` in `dir`, parsed together. Keys this Ignite does not know are reported on
/// standard error and ignored, since a newer Ignite may know them.
pub fn read_directory(dir: &Path) -> Result<Manifest, String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut files = Vec::new();
    for entry in entries {
        let path = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if path.extension().is_some_and(|e| e == "toml") {
            let text =
                std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            files.push((path, text));
        }
    }
    files.sort();
    let (manifest, unknown) =
        Manifest::from_files_with_unknown(&files).map_err(|e| e.to_string())?;
    for key in unknown {
        eprintln!("ignite: ignoring the unknown manifest key {key}; a newer Ignite may know it");
    }
    Ok(manifest)
}

/// The manifests of the tree whose working directory is `root`, from its directory `checks`
/// (`repository.checks`, relative to the tree). `None` when the tree has no such directory, as
/// in a test's tree, where the caller uses the manifests it holds. Manifests the tree has but
/// that cannot be read or parsed are an error: running the commands of other manifests on the
/// tree's sources is what reading the tree's prevents.
pub fn in_tree(root: &Path, checks: &Path) -> Result<Option<Manifest>, String> {
    let dir = root.join(checks);
    if !dir.is_dir() {
        return Ok(None);
    }
    read_directory(&dir).map(Some)
}

/// The families that the `ignite.toml` at `root` lists for the machine `hostname`: `None` when
/// there is no such file, and `Some(None)` when the file has no `families` list for this
/// machine, which means every family. A file that cannot be read or parsed is an error.
///
/// The check runner reads this from each tree it opens, so a tree that adds a family to this
/// machine runs it there, and the heartbeat reads it from the main checkout, so the hub shows
/// the list the machine runs now rather than the one it registered with.
pub fn machine_families(
    root: &Path,
    hostname: &str,
) -> Result<Option<Option<Vec<String>>>, String> {
    // A cloud session's machine sends no heartbeat, so only `[machine.<hostname>]` matters.
    Ok(read_config(root)?.map(|config| config.machine(hostname).and_then(|m| m.families.clone())))
}

/// The `[machine.<hostname>]` table of the `ignite.toml` at `root`: `None` when there is no
/// such file, and `Some(None)` when the file does not declare this machine. A cloud session's
/// machine is the one `[pool.cloud]` declares ([`Config::cloud_machine`]), running the
/// families of `manifest` that a container runs. A file that cannot be read or parsed is an
/// error.
pub fn machine_table(
    root: &Path,
    hostname: &str,
    manifest: &Manifest,
) -> Result<Option<Option<Machine>>, String> {
    Ok(read_config(root)?.map(|config| {
        config
            .machine(hostname)
            .cloned()
            .or_else(|| config.cloud_machine(hostname, manifest))
    }))
}

/// The `ignite.toml` a cloud session takes its `[pool.cloud]` table from: the one at
/// `repository.staging`. `None` when `staging` cannot be resolved or its file is missing or does
/// not parse, and the caller then reads the checkout's own.
///
/// The tip is the source because a cloud landing rebases onto it and gates there. A session
/// that read its skips from an older commit would list a family the container cannot run, and
/// give its ticket back.
///
/// With `fetch`, each candidate branch is fetched from the remote first and falls back to its
/// last-fetched tracking ref when the remote cannot be reached; without `fetch`, only the
/// last-fetched tracking ref is read. An account refusal is returned before using a cached ref.
pub fn cloud_tip_config(
    git: &dyn Git,
    repository: &Repository,
    fetch: bool,
) -> ignite_core::traits::Result<Option<Config>> {
    let branch = &repository.staging;
    let tip = if fetch {
        match git.tip(branch) {
            Ok(tip) => Some(tip),
            Err(error) if error.access_refused() => return Err(error),
            Err(_) => git.known_tip(branch).ok(),
        }
    } else {
        git.known_tip(branch).ok()
    };
    let read = |commit: Commit| {
        let text = git.read_file(&commit, "ignite.toml").ok()??;
        Config::parse_with_unknown("ignite.toml", &text)
            .ok()
            .map(|(config, _)| config)
    };
    Ok(tip.and_then(read))
}

/// Parses `text` as `ignite.toml`, accepting unknown keys as a running daemon does.
pub fn parse_config(file: &str, text: &str) -> Result<Config, String> {
    let (config, _unknown) = Config::parse_with_unknown(file, text).map_err(|e| e.to_string())?;
    Ok(config)
}

/// The `ignite.toml` at `root`, or `None` when there is no such file.
pub(crate) fn read_config(root: &Path) -> Result<Option<Config>, String> {
    let path = root.join("ignite.toml");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    parse_config(&path.to_string_lossy(), &text).map(Some)
}

/// Reads the main checkout's manifests again and hands any change to the daemon's components.
pub struct Reload {
    /// The main checkout.
    pub repo: PathBuf,
    pub config: Config,
    /// The manifests the idle work reads, and the build manager for a tree with no manifest
    /// directory.
    pub manifest: LiveManifest,
    /// The trees, whose reset keeps and prebuild lists come from the products.
    pub trees: Trees,
}

impl Reload {
    /// Reads the manifests from the main checkout. Returns whether they differed from those
    /// held, which are then replaced. Manifests that cannot be read or parsed, such as a
    /// checkout halfway through a merge, leave the held ones in place.
    pub fn run(&self) -> Result<bool, String> {
        let fresh = crate::main::read_manifest(&self.repo, &self.config)?;
        Ok(self.take(fresh))
    }

    /// Holds `fresh` if it differs from the manifests held; returns whether it did.
    pub fn take(&self, fresh: Manifest) -> bool {
        if *self.manifest.get() == fresh {
            return false;
        }
        self.trees.reload_products(&fresh);
        self.manifest.set(fresh);
        true
    }
}

/// The commit dispatch reads declarations from: the cached staging tip, or the cached master
/// tip when staging was never fetched.
fn dispatch_commit(repo: &Path, repository: &Repository) -> Result<Commit, String> {
    ignite_git::refs::cached_tip(repo, &repository.remote, &repository.staging)
        .or_else(|error| match error {
            ignite_core::traits::Error::NotFound(_) => {
                ignite_git::refs::cached_tip(repo, &repository.remote, &repository.master)
            }
            other => Err(other),
        })
        .map_err(|error| error.to_string())
}

/// [`machine_families`] for the `ignite.toml` of the commit [`DispatchManifest::refresh`] reads,
/// so the heartbeat reports the family list of the commit whose family declarations the hub
/// publishes. Falls back to the main checkout at `repo` when that commit cannot be read.
pub fn dispatch_machine_families(
    repo: &Path,
    repository: &Repository,
    hostname: &str,
) -> Result<Option<Option<Vec<String>>>, String> {
    let committed = dispatch_commit(repo, repository).and_then(|commit| {
        let config = dispatch_config(repo, &commit)?;
        Ok(config.machine(hostname).and_then(|m| m.families.clone()))
    });
    match committed {
        Ok(families) => Ok(Some(families)),
        Err(_) => machine_families(repo, hostname),
    }
}

fn dispatch_config(repo: &Path, commit: &Commit) -> Result<Config, String> {
    let files = ignite_git::committed::text_files(repo, commit, Path::new("."), "toml")
        .map_err(|error| error.to_string())?;
    let (path, text) = files
        .into_iter()
        .find(|(path, _)| path.file_name().is_some_and(|name| name == "ignite.toml"))
        .ok_or("the commit has no ignite.toml")?;
    let (config, _) = Config::parse_with_unknown(&path.to_string_lossy(), &text)
        .map_err(|error| error.to_string())?;
    Ok(config)
}

fn reviewed_policy(ctx: &crate::server::Context) -> Option<Config> {
    cloud_tip_config(ctx.git.as_ref(), &ctx.config.repository, false)
        .ok()
        .flatten()
}

fn candidate_policy(ctx: &crate::server::Context) -> Option<Config> {
    reviewed_policy(ctx)
}

fn policy_changed(current: &Config, fresh: &Config) -> bool {
    fresh.effective_candidate() != current.effective_candidate()
        || fresh.effective_train() != current.effective_train()
        || fresh.repository.train != current.repository.train
        || fresh.audits != current.audits
        || fresh.gate != current.gate
        || fresh.rules.protected != current.rules.protected
}

/// A landing or a tip round can run across a committed switch. A cached
/// startup context must not push under an obsolete policy.
pub fn candidate_policy_changed(ctx: &crate::server::Context) -> bool {
    candidate_policy(ctx).is_some_and(|config| policy_changed(&ctx.config, &config))
}

/// A change in audit health alone cannot invalidate a scheduled pass on master.
pub fn schedule_policy_changed(ctx: &crate::server::Context) -> bool {
    reviewed_policy(ctx).is_some_and(|config| policy_changed(&ctx.config, &config))
}

/// How often a gate asks for the audit health, or a round for the train's budget, before it
/// goes on without an answer.
const HUB_TRIES: u32 = 3;

/// Whether the hub confirms that the audits are on and paid up. A request that fails is sent
/// again: on 2026-12-23 one cloud landing got no healthy answer while the landings beside it
/// did, and its gate then listed every family for both of its passes, an hour in all.
fn audits_healthy(ctx: &crate::server::Context) -> bool {
    confirmed(|| {
        ctx.hub
            .audit_work(&ignite_core::explore::AuditRequest::Health)
    })
}

fn confirmed(
    ask: impl Fn() -> ignite_core::traits::Result<ignite_core::explore::AuditReply>,
) -> bool {
    (0..HUB_TRIES)
        .find_map(|_| ask().ok())
        .is_some_and(|health| health.healthy && health.enabled && !health.overdue)
}

/// Warn when the audit service is overdue or unverified without demoting the
/// configured gate into legacy mode. Only an explicit rollback in `ignite.toml`
/// (`zero_extra_builds = false`) restores the legacy gate.
fn effective_gate(ctx: &crate::server::Context, config: &Config) {
    if config.gate.zero_extra_builds && config.audits.enabled() && !audits_healthy(ctx) {
        let warning =
            "Audit service is overdue or unverified; keeping the configured landing gate.";
        eprintln!("ignite: {warning}");
        crate::steps::step(warning);
    }
}

/// A configuration-only landing may change verifier assignments or restore the
/// continuous policy while the daemon and its startup context stay alive.
pub fn refresh_tip_policy(ctx: &mut crate::server::Context) {
    if let Some(config) = candidate_policy(ctx) {
        effective_gate(ctx, &config);
        apply_policy(ctx, config);
    }
}

/// Only the verifier can finish a train after the reviewed switch goes off.
/// Landings and scheduled workers keep reading the reviewed configuration.
pub fn refresh_verifier_policy(ctx: &mut crate::server::Context) {
    if let Some(mut config) = candidate_policy(ctx) {
        effective_gate(ctx, &config);
        restore_draining_train(ctx, &mut config);
        keep_train_budget(ctx, &mut config);
        apply_policy(ctx, config);
    }
}

fn restore_draining_train(ctx: &crate::server::Context, config: &mut Config) {
    use ignite_core::tipround::shared::{Command, train::VERSION};
    if config.effective_train().is_some() {
        return;
    }
    let Some(policy) = ctx
        .hub
        .candidate_round(&Command::Recovery)
        .ok()
        .and_then(|reply| reply.draining)
        .filter(|policy| policy.train_version == Some(VERSION))
    else {
        return;
    };
    let Some(settings) = policy.train else {
        return;
    };
    config.candidate = policy.candidate;
    config.repository.train = Some(settings.reference);
    config.train = ignite_core::config::Train {
        enabled: true,
        interval_hours: settings.interval_hours,
        defer_after_minutes: settings.defer_after_minutes,
        switch_off_unattributed: settings.switch_off_unattributed,
        repair_after_verdicts: settings.repair_after_verdicts,
        repair_silent_minutes: settings.repair_silent_minutes,
        deadline_minutes: settings.deadline_minutes,
        helpers: settings.helpers,
        ..std::mem::take(&mut config.train)
    };
}

/// Gives the round the active train's budget while a longer one, already in the reviewed
/// configuration, waits for the next cut. Under the longer one the round would require checks
/// the train was not cut to verify, and the hub never lets a train's obligations shrink.
pub(crate) fn keep_train_budget(ctx: &crate::server::Context, config: &mut Config) {
    use ignite_core::tipround::shared::Command;
    if config.effective_train().is_none() {
        return;
    }
    let held = (0..HUB_TRIES).find_map(|_| ctx.hub.candidate_round(&Command::Recovery).ok());
    if let Some(budget) = held.and_then(|reply| reply.budget) {
        config.train.verify_minutes = budget.verify_minutes;
        config.train.deadline_minutes = budget.deadline_minutes;
    }
}

/// The hub can retain the train roster and ref for recovery. A change to
/// gate coverage or protection must still interrupt a running verifier.
pub fn verifier_policy_changed(ctx: &crate::server::Context) -> bool {
    candidate_policy(ctx).is_some_and(|mut fresh| {
        if ctx.config.effective_train().is_some() {
            restore_draining_train(ctx, &mut fresh);
        }
        // The train's schedule says when the next train is cut and what happens when a repair
        // window ends, and its helpers say which machines may run portable batches, not what
        // this round verifies, so the hub keeps the train's generation when only those change
        // (`Policy::same_train_evidence`) and the round goes on.
        if fresh.train.enabled && ctx.config.train.enabled {
            fresh.train = ctx.config.train.clone();
        }
        policy_changed(&ctx.config, &fresh)
    })
}

/// Scheduled workers follow committed switches even while the gate requires full coverage.
pub fn refresh_schedule_policy(ctx: &mut crate::server::Context) {
    if let Some(config) = reviewed_policy(ctx) {
        apply_policy(ctx, config);
    }
}

fn apply_policy(ctx: &mut crate::server::Context, config: Config) {
    ctx.config.pool.adaptive_dispatch = config.pool.adaptive_dispatch;
    ctx.config.gate = config.gate;
    ctx.config.audits = config.audits;
    ctx.config.candidate = config.candidate;
    ctx.config.train = config.train;
    ctx.config.repository.train = config.repository.train;
    ctx.config.rules = config.rules;
    ctx.config.machine = config.machine;
    ctx.config.revert = config.revert;
    ctx.config.tip = config.tip;
}

/// Publishes the latest reviewed check declarations for dispatch. The hub runs in a separate
/// process from the daemon that fetches staging, so this reads the locally fetched commit.
pub struct DispatchManifest {
    pub repo: PathBuf,
    pub repository: Repository,
    pub published: Option<Commit>,
}

impl DispatchManifest {
    pub fn refresh(&mut self, conn: &rusqlite::Connection) -> Result<(), String> {
        self.refresh_at(
            conn,
            ignite_core::traits::Clock::now(&ignite_core::time::SystemClock),
        )
    }

    fn refresh_at(
        &mut self,
        conn: &rusqlite::Connection,
        now: ignite_core::time::Timestamp,
    ) -> Result<(), String> {
        let config = &self.repository;
        let commit = dispatch_commit(&self.repo, config)?;
        if self.published.as_ref() == Some(&commit) {
            return Ok(());
        }
        let files = ignite_git::committed::text_files(&self.repo, &commit, &config.checks, "toml")
            .map_err(|error| error.to_string())?;
        let (mut manifest, _) =
            Manifest::from_files_with_unknown(&files).map_err(|error| error.to_string())?;
        let landed = dispatch_config(&self.repo, &commit)?;
        ignite_store::hub::audits::publish(conn, &landed.audits)
            .map_err(|error| error.to_string())?;
        let errors = manifest.share_errors(&landed);
        if !errors.is_empty() && landed.family_shares() {
            return Err(errors.join("\n"));
        }
        // The stricter gate can require the same checks on a candidate. It must
        // leave master sweeps and already promoted nightly selections in place.
        let mut nightly = manifest.clone();
        nightly.select_stage(&landed, RunStage::TipAfter);
        let schedules = ignite_core::tipround::native::schedules(&landed, &nightly);
        let matrix_minutes = nightly.cloud_minutes(&landed);
        let rotations: BTreeSet<_> = nightly
            .families
            .iter()
            .filter(|(_, declared)| {
                let family = &declared.family;
                landed.family_shares()
                    && !family.scheduled(&landed)
                    && family.kind == ignite_core::manifest::Kind::Regression
                    && !family.builds
                    && family.cpu_minutes.is_some()
            })
            .map(|(name, _)| name.clone())
            .collect();

        manifest.select_stage(&landed, RunStage::TipBefore);
        ignite_hub::routes::dispatch::publish_check_families(conn, &manifest)
            .map_err(|error| error.to_string())?;
        let mut policy = ignite_core::tipround::shared::Policy::from_config(&landed);
        policy.matrix_minutes = matrix_minutes;
        let verifies = |family: &ignite_core::manifest::Family| match policy.train {
            Some(_) => family.train_required(),
            None => !family.scheduled(&landed),
        };
        for (name, declared) in &manifest.families {
            let family = &declared.family;
            if landed.family_shares() {
                if family.behavior_path {
                    policy.behavior_paths.insert(name.clone());
                }
                policy.preserve_prefixes.extend(
                    family
                        .preserve_prefixes
                        .iter()
                        .map(|prefix| format!("{name}:{prefix}")),
                );
            }
            if policy.family_shares && rotations.contains(name) {
                policy.rotation.insert(name.clone());
                if family.harness_advisories {
                    policy.advisory_families.insert(name.clone());
                }
            }
            let platforms = family.required_platforms();
            if verifies(family)
                && family.kind == ignite_core::manifest::Kind::Regression
                && !platforms.is_empty()
            {
                policy
                    .native
                    .insert(name.clone(), platforms.into_iter().collect());
            }
        }
        policy.train_platforms = train_platforms(&landed, &manifest, &policy);
        policy.builds.extend(
            manifest
                .families
                .iter()
                .filter(|(_, d)| d.family.builds && verifies(&d.family))
                .map(|(name, _)| name.clone()),
        );
        if !ignite_store::hub::candidate_round::publish_dispatch(
            conn, &policy, &schedules, &rotations, now,
        )
        .map_err(|error| error.to_string())?
        {
            // The next refresh must retry even when staging has not moved.
            self.published = None;
            return Ok(());
        }
        ignite_hub::routes::dispatch::adaptive::publish(conn, landed.pool.adaptive_dispatch)
            .map_err(|error| error.to_string())?;
        self.published = Some(commit);
        Ok(())
    }
}

/// The platforms a train waits for: a platform some family must pass on, and the platform
/// that verifies each portable family the train runs. Empty when trains are off.
fn train_platforms(
    config: &ignite_core::config::Config,
    manifest: &ignite_core::manifest::Manifest,
    policy: &ignite_core::tipround::shared::Policy,
) -> std::collections::BTreeSet<ignite_core::config::Os> {
    if policy.train.is_none() {
        return std::collections::BTreeSet::new();
    }
    let hosts = config.candidate_hosts();
    policy
        .native
        .values()
        .flatten()
        .copied()
        .chain(
            manifest
                .families
                .iter()
                .filter(|(_, d)| d.family.platforms.is_any() && d.family.train_required())
                .filter_map(|(name, _)| config.portable_verifier(name)),
        )
        .filter(|os| hosts.contains_key(os))
        .collect()
}

#[cfg(test)]
#[path = "manifests_tests.rs"]
mod tests;
