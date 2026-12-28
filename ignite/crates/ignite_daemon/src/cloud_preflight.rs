//! Cloud session preflight, run during `ignite start` before any build begins.
//!
//! A cloud container can fail to land for environment reasons that would otherwise appear only at
//! the end of a long run: a disk with no room to build, a check family that the container cannot run (either skipped on cloud but
//! required by the ticket, or missing a calibration digest after rebasing onto `staging`), or a
//! measurement runtime that does not match the calibration profile.
//!
//! [`CloudStartVerb`] wraps [`crate::claim::StartVerb`] on a cloud machine. After the ticket is
//! claimed and the checkout tree is leased at its base commit, it runs [`run`] to produce one
//! [`Verdict`] covering three checks:
//!
//! 1. **Gate families** under the `[pool.cloud]` table from [`crate::manifests::cloud_tip_config`]
//!    (from `staging`, falling back to the checkout), plus any family the
//!    ticket requires that is skipped or unsupported on Linux, or any refused path.
//! 2. **Calibrated runtime** for every `machine_relative` JSONL regression family in that
//!    post-rebase gate list, by running its `list` command in the leased tree and verifying that it exits zero and
//!    reports a calibration digest on every listed check. Before the listing, preflight makes
//!    current each product in the family's `needs` that compiles nothing (such as a Python
//!    environment), because the container's snapshot may hold one built from older inputs. It
//!    builds no compiling product, since the build pack is not unpacked yet. The command and
//!    products come from the leased tree's own declaration of the family, since they run
//!    against that tree's sources.
//!    A family the gate would leave to tip verification for this ticket, because the ticket names
//!    none of its `dispatch_paths`, is not probed (see [`crate::cloud_preflight_scope`]).
//! 3. **Build pack existence and disk fit** against `[hub.mirror]` (`seed_fit::fit`): when the
//!    fast checks pass, the pack is unpacked in the same pass; when a fast check already failed,
//!    only the manifest and disk fit are probed so the verdict still reports pack status without
//!    extracting. A pack only saves building time, so one that is missing, was cut short twice or
//!    cannot be read leaves the landing to build what is missing. One that does not fit fails
//!    the check only in a container with no build outputs of its own and less free disk than its
//!    first build needs ([`cold_build_room`]). `ignite start` runs again in a container that has
//!    worked for hours, whose outputs fill much of its disk, and that container needs no pack to
//!    land. A new container with 15 GB free can hold a build of what its ticket changes, though
//!    not a pack that holds every product: on December 27, 2026 a pack that had grown to 50 GB
//!    released the ticket of each such container, 21 times in two hours.
//!
//! When the verdict fails, [`CloudStartVerb`] releases the ticket immediately with the failure
//! reasons and prints the verdict. A failure of the pack or runtime check is the container's,
//! not the ticket's, so it is released with [`ReleaseCause::CloudEnvironment`], which the hub
//! does not count toward holding the ticket back. A failure of the gate check says the ticket
//! cannot run on cloud, and is released as the worker giving up.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use ignite_core::capacity::BYTES_PER_GB;
use ignite_core::config::{CloudPool, Os};
use ignite_core::ids::{Commit, TreeId};
use ignite_core::manifest::{Adapter, Kind, Manifest};
use ignite_core::protocol::Class;
use ignite_core::protocol::client::{Exit, Reply, Request};
use ignite_core::protocol::hub::ReleaseCause;
use ignite_core::protocol::tickets::Ticket;
use ignite_core::traits::{BuildResult, CommandSpec};
use serde_json::{Value, json};

use crate::checks::adapters;
use crate::claim::{Claims, HeldInfo, StartVerb};
use crate::cloud_preflight_scope::TicketScope;
use crate::cloud_trees;
use crate::manifests::{LiveManifest, cloud_tip_config, in_tree};
use crate::server::{Context, Verb};
use crate::trees::{CLOUD_HEADROOM_BYTES, NoRoom, PackOutcome, PackProbe, Shortfall, Trees};

/// Hang limit for a single preflight family listing (e.g. probing a calibrated runtime).
const PROBE_HANG_LIMIT_S: u64 = 300;

/// Result of one preflight check (pack fit, post-rebase gate families, or calibrated runtime).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckVerdict {
    pub ok: bool,
    pub summary: String,
    pub problems: Vec<String>,
}

impl CheckVerdict {
    fn ok(summary: impl Into<String>) -> Self {
        Self {
            ok: true,
            summary: summary.into(),
            problems: Vec::new(),
        }
    }

    fn fail(summary: impl Into<String>, problems: Vec<String>) -> Self {
        Self {
            ok: false,
            summary: summary.into(),
            problems,
        }
    }
}

/// The single preflight verdict printed by `ignite start` on a cloud machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    pub pack: CheckVerdict,
    pub gate: CheckVerdict,
    pub runtime: CheckVerdict,
}

impl Verdict {
    /// Whether every preflight check passed and the session can proceed to build and land.
    pub fn passed(&self) -> bool {
        self.pack.ok && self.gate.ok && self.runtime.ok
    }

    /// The release cause for a failed verdict: a gate failure says the ticket cannot run in a
    /// cloud container, and any other failure is the container's own.
    pub fn release_cause(&self) -> ReleaseCause {
        if self.gate.ok {
            ReleaseCause::CloudEnvironment
        } else {
            ReleaseCause::GaveUp
        }
    }

    /// All concrete failure reasons across the three checks, in display order.
    pub fn reasons(&self) -> Vec<String> {
        self.pack
            .problems
            .iter()
            .chain(&self.gate.problems)
            .chain(&self.runtime.problems)
            .cloned()
            .collect()
    }

    /// Formats the verdict in Ignite's column-aligned style.
    pub fn render(&self) -> String {
        let state = if self.passed() { "pass" } else { "fail" };
        let mut out = String::new();
        let _ = writeln!(out, "preflight {state}");
        let _ = writeln!(out, "  pack     {}", self.pack.summary);
        let _ = writeln!(out, "  gate     {}", self.gate.summary);
        let _ = write!(out, "  runtime  {}", self.runtime.summary);
        out
    }

    /// JSON representation included in `ignite start --json`.
    pub fn json(&self) -> Value {
        json!({
            "passed": self.passed(),
            "pack": {
                "ok": self.pack.ok,
                "summary": self.pack.summary,
                "problems": self.pack.problems,
            },
            "gate": {
                "ok": self.gate.ok,
                "summary": self.gate.summary,
                "problems": self.gate.problems,
            },
            "runtime": {
                "ok": self.runtime.ok,
                "summary": self.runtime.summary,
                "problems": self.runtime.problems,
            },
        })
    }
}

/// How preflight inspects or unpacks the cloud build pack for a leased tree.
///
/// Production uses [`TreesPackBackend`]; tests inject a fake that exercises `seed_fit::fit` or
/// scripts a [`PackProbe`]/[`PackOutcome`] without `curl` or `zstd`.
pub trait PackBackend: Send + Sync {
    /// Checks whether a compatible pack exists for `tree` and fits the free disk, without
    /// extracting its files. `fallback` is searched when `HEAD`'s ancestors have no usable pack.
    fn probe(
        &self,
        tree: &TreeId,
        url: &str,
        required: &[String],
        fallback: Option<&Commit>,
    ) -> Result<PackProbe, String>;

    /// Unpacks the pack for `tree` when the other preflight checks passed. `fallback` is searched
    /// when `HEAD`'s ancestors have no usable pack.
    fn unpack(
        &self,
        tree: &TreeId,
        url: &str,
        required: &[String],
        fallback: Option<&Commit>,
    ) -> Result<PackOutcome, String>;

    /// Whether `tree` holds build outputs a landing can go on from without a pack.
    fn has_outputs(&self, tree: &TreeId, required: &[String]) -> bool;
}

/// Production [`PackBackend`] backed by [`Trees`].
pub struct TreesPackBackend(pub Trees);

impl PackBackend for TreesPackBackend {
    fn probe(
        &self,
        tree: &TreeId,
        url: &str,
        required: &[String],
        fallback: Option<&Commit>,
    ) -> Result<PackProbe, String> {
        self.0.probe_cloud_pack(tree, url, required, fallback)
    }

    fn unpack(
        &self,
        tree: &TreeId,
        url: &str,
        required: &[String],
        fallback: Option<&Commit>,
    ) -> Result<PackOutcome, String> {
        let started = Instant::now();
        let result = self.0.unpack_cloud_pack(tree, url, required, fallback);
        cloud_trees::report(tree, &result, started, "starts from", false);
        result
    }

    fn has_outputs(&self, tree: &TreeId, required: &[String]) -> bool {
        self.0.has_build_outputs(tree, required)
    }
}

/// Runs the full cloud preflight for a claimed ticket and leased tree.
pub(crate) fn run(
    ctx: &Context,
    held: &HeldInfo,
    fallback_manifest: &LiveManifest,
    packs: &dyn PackBackend,
) -> ignite_core::traits::Result<Verdict> {
    let step = crate::steps::during("checking the cloud gate policy");
    let policy = resolve_cloud_config(ctx)?;
    // Prose paths count only under a top directory the tree tracks, as in dispatch.
    let scope = held.detail.as_ref().map(|ticket| {
        let tracked = ignite_git::tracked::files(&held.path).unwrap_or_default();
        TicketScope::of(ticket, &tracked)
    });
    let (gate, manifest, gate_families, required_paths) =
        check_gate(ctx, held, scope.as_ref(), fallback_manifest, policy);
    // The listing runs against the leased tree's sources, which may be a saved branch from
    // before `staging`, so it uses the tree's own declaration of each family.
    let tree_manifest = in_tree(&held.path, &ctx.config.repository.checks)
        .ok()
        .flatten();
    drop(step);
    let step = crate::steps::during("checking the cloud measurement runtime");
    let runtime = check_runtime(
        ctx,
        &held.tree,
        &held.path,
        tree_manifest.as_ref().unwrap_or(&manifest),
        &gate_families,
        scope.as_ref(),
    );
    let fast_ok = gate.ok && runtime.ok;
    let room = cold_build_room(&manifest, &gate_families);
    drop(step);
    let _step = crate::steps::during("checking the cloud build pack");
    let pack = check_pack(ctx, &held.tree, &required_paths, room, fast_ok, packs);
    Ok(Verdict {
        pack,
        gate,
        runtime,
    })
}

/// Resolves the post-rebase `[pool.cloud]` config and check manifest, computes the gate family
/// list, and checks whether the ticket requires any skipped/unsupported family or refused path.
fn check_gate(
    ctx: &Context,
    held: &HeldInfo,
    scope: Option<&TicketScope>,
    fallback_manifest: &LiveManifest,
    (source, cloud): (&str, Option<CloudPool>),
) -> (CheckVerdict, Manifest, Vec<String>, Vec<String>) {
    let manifest = post_rebase_manifest(ctx, &held.path, fallback_manifest);
    let Some(cloud) = cloud else {
        let msg = "ignite.toml has no [pool.cloud]".to_owned();
        return (
            CheckVerdict::fail(msg.clone(), vec![msg]),
            manifest,
            Vec::new(),
            Vec::new(),
        );
    };

    let mut gate_families: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    for (name, declared) in &manifest.families {
        if declared.family.kind != Kind::Regression
            || !declared.family.platforms.supports(Os::Linux)
        {
            continue;
        }
        if cloud.skips.contains_key(name) {
            skipped.push(name.clone());
        } else {
            gate_families.push(name.clone());
        }
    }
    gate_families.sort();
    skipped.sort();

    let mut problems = Vec::new();
    if let (Some(ticket), Some(scope)) = (&held.detail, scope) {
        check_ticket_fit(ticket, scope, &cloud, &manifest, &mut problems);
    }

    let list = if gate_families.is_empty() {
        "none".to_owned()
    } else {
        gate_families.join(", ")
    };
    let mut summary = format!("{source}: {list} ({} skipped)", skipped.len());
    if !problems.is_empty() {
        summary.push_str("; ");
        summary.push_str(&problems.join("; "));
    }
    let verdict = if problems.is_empty() {
        CheckVerdict::ok(summary)
    } else {
        CheckVerdict::fail(summary, problems)
    };
    (verdict, manifest, gate_families, cloud.repack_paths)
}

/// Picks `[pool.cloud]` from `cloud_tip_config` (staging) or `ctx.config`, and labels which
/// source it came from.
fn resolve_cloud_config(
    ctx: &Context,
) -> ignite_core::traits::Result<(&'static str, Option<CloudPool>)> {
    let repo = &ctx.config.repository;
    if let Some(tip) = cloud_tip_config(ctx.git.as_ref(), repo, true)?
        && let Some(cloud) = tip.pool.cloud
    {
        return Ok(("staging", Some(cloud)));
    }
    Ok(("checkout", ctx.config.pool.cloud.clone()))
}

/// Reads the check manifests as they stand on `staging` (post-rebase), falling back to the
/// leased tree's manifests and then the daemon's live manifest.
fn post_rebase_manifest(ctx: &Context, tree_path: &Path, fallback: &LiveManifest) -> Manifest {
    let repo = &ctx.config.repository;
    if let Ok(commit) = ctx.git.known_tip(&repo.staging)
        && let Ok(files) =
            ignite_git::committed::text_files(&ctx.repo, &commit, &repo.checks, "toml")
        && !files.is_empty()
        && let Ok((manifest, _)) = Manifest::from_files_with_unknown(&files)
    {
        return manifest;
    }
    if let Ok(Some(manifest)) = in_tree(tree_path, &repo.checks) {
        return manifest;
    }
    (*fallback.get()).clone()
}

/// Checks whether `ticket` requires an OS, path, or check family that this cloud session cannot
/// run under `cloud`.
fn check_ticket_fit(
    ticket: &Ticket,
    scope: &TicketScope,
    cloud: &CloudPool,
    manifest: &Manifest,
    problems: &mut Vec<String>,
) {
    if let Some(os) = ticket.needs_os
        && os != Os::Linux
    {
        problems.push(format!("ticket needs {os}, not linux"));
    }

    let explicit = &scope.required;
    for family in explicit {
        if let Some(reason) = cloud.skips.get(family) {
            problems.push(format!(
                "{family} is skipped on cloud ({reason}) but required"
            ));
        } else if let Some(declared) = manifest.families.get(family)
            && !declared.family.platforms.supports(Os::Linux)
        {
            problems.push(format!("{family} does not run on linux but is required"));
        }
    }

    // Explicit check repairs are governed by their required families above, matching dispatch.
    if explicit.is_empty() {
        for file in cloud.refused(&scope.named) {
            problems.push(format!("names {file}, matching [pool.cloud] refuse_paths"));
        }
        for file in cloud.refused(&scope.saved) {
            problems.push(format!(
                "saved branch changes {file}, matching [pool.cloud] refuse_paths"
            ));
        }
    }
}

/// Probes every `machine_relative` JSONL family in `gate_families` by running its `list` command,
/// verifying that the runtime matches its calibration profile and emits a calibration digest.
///
/// `manifest` is the leased tree's own, not `staging`'s. A ticket with saved work checks out its
/// saved branch, which can predate `staging`. When the project's Python package was renamed,
/// two cloud sessions on a saved branch from before the rename ran `staging`'s listing command,
/// which imports the new package name, against a tree that held only the old one, and both
/// failed preflight. A family the tree does not declare is not probed: the tree cannot run it,
/// and the gate after rebasing will list it with `staging`'s sources.
///
/// Each product in the family's `needs` that compiles nothing is made current first. A cloud
/// container starts from an environment snapshot whose build outputs (a Python virtual
/// environment, say) were made from the inputs of the day it was taken. When those inputs have
/// changed since, the listing would otherwise run against stale outputs and fail for a reason
/// that is the container's, not the calibration's.
///
/// A family the landing gate would leave to tip verification for this ticket is not probed
/// ([`TicketScope::leaves_unprobed`]), and the summary names it as skipped.
fn check_runtime(
    ctx: &Context,
    tree: &TreeId,
    tree_path: &Path,
    manifest: &Manifest,
    gate_families: &[String],
    scope: Option<&TicketScope>,
) -> CheckVerdict {
    let calibrated: Vec<(&str, &ignite_core::manifest::Family)> = gate_families
        .iter()
        .filter_map(|name| {
            let declared = manifest.families.get(name)?;
            (declared.family.machine_relative && declared.family.adapter == Adapter::Jsonl)
                .then_some((name.as_str(), &declared.family))
        })
        .collect();
    if calibrated.is_empty() {
        return CheckVerdict::ok("no calibrated families");
    }

    let mut ok_parts = Vec::new();
    let mut problems = Vec::new();
    for (name, family) in calibrated {
        if scope.is_some_and(|scope| scope.leaves_unprobed(name, family)) {
            ok_parts.push(format!(
                "{name} not probed (ticket names none of its files)"
            ));
            continue;
        }
        match probe(ctx, tree, tree_path, manifest, name, family) {
            Ok(digest) => ok_parts.push(format!("{name} calibrated ({digest})")),
            Err(problem) => problems.push(problem),
        }
    }

    if problems.is_empty() {
        CheckVerdict::ok(ok_parts.join(", "))
    } else {
        let summary = if ok_parts.is_empty() {
            problems.join("; ")
        } else {
            format!("{}; {}", ok_parts.join(", "), problems.join("; "))
        };
        CheckVerdict::fail(summary, problems)
    }
}

/// Runs `family`'s listing under the probe's hang limit and returns the first 12 characters of
/// its calibration digest, or the reason the runtime cannot measure it.
fn probe(
    ctx: &Context,
    tree: &TreeId,
    tree_path: &Path,
    manifest: &Manifest,
    name: &str,
    family: &ignite_core::manifest::Family,
) -> Result<String, String> {
    let Some(list_cmd) = family.list.as_deref() else {
        return Err(format!("{name}: has no list command"));
    };
    let args = adapters::words(list_cmd);
    if args.is_empty() {
        return Err(format!("{name}: has an empty list command"));
    }
    build_listing_products(ctx, tree, manifest, name, family)?;
    let spec = CommandSpec {
        args,
        cwd: tree_path.to_path_buf(),
        env: vec![("IGNITE_MACHINE".to_owned(), ctx.machine.as_str().to_owned())],
        class: Class::Agent,
        cores: 1,
        resources: Vec::new(),
        grows: false,
        tree: Some(tree.clone()),
        ticket: None,
        hang_limit_s: Some(PROBE_HANG_LIMIT_S),
        reserve: None,
    };
    let result = ctx.launcher.run(&spec);
    let text = if result.output.as_os_str().is_empty() {
        String::new()
    } else {
        std::fs::read_to_string(&result.output).unwrap_or_default()
    };
    let diagnostic = non_json_diagnostic(&text);

    if result.hung {
        return Err(format!("{name}: runtime probe hung"));
    }
    if result.exit != Some(0) {
        let code = result
            .exit
            .map_or_else(|| "signal".to_owned(), |c| c.to_string());
        return Err(with_diagnostic(
            format!("{name}: list exited {code}"),
            diagnostic.as_deref(),
        ));
    }
    let listed = adapters::jsonl_list(&text, name);
    if listed.is_empty() {
        return Err(with_diagnostic(
            format!("{name}: list returned no checks"),
            diagnostic.as_deref(),
        ));
    }
    if let Some(refused) = listed.iter().find_map(|c| c.refused.as_deref()) {
        return Err(with_diagnostic(
            format!("{name}: {refused}"),
            diagnostic.as_deref(),
        ));
    }
    let missing = listed
        .iter()
        .any(|c| c.digest.as_deref().is_none_or(str::is_empty));
    if missing {
        return Err(with_diagnostic(
            format!("{name}: no calibration digest"),
            diagnostic.as_deref(),
        ));
    }
    let digest = listed[0].digest.as_deref().unwrap_or("");
    let short_digest = &digest[..digest.len().min(12)];
    Ok(short_digest.to_owned())
}

/// Makes current each product in `family.needs` that takes no build slot (compiles nothing),
/// so that the listing does not run against outputs left from the container's snapshot.
/// Compiling products are left to the checks, after the build pack is unpacked.
fn build_listing_products(
    ctx: &Context,
    tree: &TreeId,
    manifest: &Manifest,
    name: &str,
    family: &ignite_core::manifest::Family,
) -> Result<(), String> {
    for product in &family.needs {
        let Some(declared) = manifest.products.get(product) else {
            continue;
        };
        if declared.uses_build_slot() {
            continue;
        }
        if let BuildResult::Failed { output, .. } = ctx.builds.ensure(tree, product, &[]) {
            let text = std::fs::read_to_string(&output).unwrap_or_default();
            let last = text.lines().map(str::trim).rfind(|line| !line.is_empty());
            return Err(with_diagnostic(
                format!("{name}: {product} failed to build"),
                last,
            ));
        }
    }
    Ok(())
}

/// Extracts non-JSON diagnostic lines (such as a calibration setup error written to stderr) from
/// a family listing's combined output.
fn non_json_diagnostic(text: &str) -> Option<String> {
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('{'))
        .take(2)
        .collect();
    (!lines.is_empty()).then(|| lines.join(" | "))
}

fn with_diagnostic(base: String, diagnostic: Option<&str>) -> String {
    match diagnostic {
        Some(diag) => format!("{base} ({diag})"),
        None => base,
    }
}

/// The commit whose build pack preflight falls back to when `HEAD` (for example, a saved ticket
/// branch based on an older commit) has no usable pack on the mirror: the `repository.staging`
/// tip.
fn fallback_pack_commit(ctx: &Context) -> Option<Commit> {
    let repo = &ctx.config.repository;
    ctx.git
        .known_tip(&repo.staging)
        .or_else(|_| ctx.git.tip(&repo.staging))
        .ok()
}

/// The free bytes with which a container that holds no build outputs can build without a pack:
/// the largest `cold_gb` among the products the gate's families need, and at least the free space
/// below which a build deletes outputs before it starts. Builds after the first reclaim what
/// they do not use, so the sizes are not added up.
fn cold_build_room(manifest: &Manifest, gate_families: &[String]) -> u64 {
    gate_families
        .iter()
        .filter_map(|name| manifest.families.get(name))
        .flat_map(|declared| &declared.family.needs)
        .filter_map(|product| manifest.products.get(product)?.cold_gb)
        .map(|gb| u64::from(gb) * BYTES_PER_GB)
        .fold(CLOUD_HEADROOM_BYTES, u64::max)
}

/// Checks build pack existence and disk fit (and unpacks when `fast_ok` is true). A landing
/// needs no pack, only room to build, so a pack that cannot be used fails the check only when
/// it does not fit, the checkout has no build outputs of its own to go on from, and less than
/// `room` bytes ([`cold_build_room`]) are free.
fn check_pack(
    ctx: &Context,
    tree: &TreeId,
    required: &[String],
    room: u64,
    fast_ok: bool,
    packs: &dyn PackBackend,
) -> CheckVerdict {
    let Some(mirror) = &ctx.config.hub.mirror else {
        return CheckVerdict::ok("no mirror configured");
    };
    let fallback = fallback_pack_commit(ctx);
    let fits = |commit: &Commit, behind: usize, shortfall: Option<Shortfall>| {
        let c = short(commit);
        CheckVerdict::ok(match shortfall {
            Some(sf) => format!("{c} fits ({sf})"),
            None => format!("{c} fits ({behind} behind)"),
        })
    };
    let without = |reason: String, has_room: bool| {
        if packs.has_outputs(tree, required) {
            CheckVerdict::ok(format!("keeps the checkout's build outputs: {reason}"))
        } else if has_room {
            CheckVerdict::ok(format!("none, so the first build is a full one: {reason}"))
        } else {
            CheckVerdict::fail(reason.clone(), vec![reason])
        }
    };
    let no_room = |short: NoRoom| {
        let has_room = short.free >= room;
        without(short.reason, has_room)
    };
    if fast_ok {
        match packs.unpack(tree, &mirror.url, required, fallback.as_ref()) {
            Ok(PackOutcome::Unpacked {
                commit,
                behind,
                shortfall,
                ..
            }) => fits(&commit, behind, shortfall),
            Ok(PackOutcome::Skipped(reason)) if reason.starts_with("the checkout's build, at ") => {
                CheckVerdict::ok(reason)
            }
            Ok(PackOutcome::NoRoom(short)) => no_room(short),
            Ok(PackOutcome::InUse(command)) => {
                without(format!("{command} is using the build directories"), true)
            }
            Ok(PackOutcome::Skipped(reason) | PackOutcome::NotUseful(reason)) | Err(reason) => {
                without(reason, true)
            }
        }
    } else {
        match packs.probe(tree, &mirror.url, required, fallback.as_ref()) {
            Ok(PackProbe::UpToDate { built, pack }) => CheckVerdict::ok(format!(
                "already built at {} (pack {})",
                short(&built),
                short(&pack)
            )),
            Ok(PackProbe::Fits {
                commit,
                behind,
                shortfall,
            }) => fits(&commit, behind, shortfall),
            Ok(PackProbe::NoRoom(short)) => no_room(short),
            Ok(PackProbe::Unusable(reason)) | Err(reason) => without(reason, true),
        }
    }
}

fn short(commit: &Commit) -> &str {
    let text = commit.as_str();
    &text[..text.len().min(7)]
}

/// `ignite start` on a cloud machine: runs [`StartVerb`], then runs cloud preflight before any
/// build, prints the verdict, and releases the ticket immediately when the session cannot land.
pub struct CloudStartVerb {
    pub inner: StartVerb,
    pub claims: Arc<Claims>,
    pub manifest: LiveManifest,
    pub packs: Arc<dyn PackBackend>,
}

impl CloudStartVerb {
    pub fn for_trees(claims: Arc<Claims>, manifest: LiveManifest, trees: Trees) -> Self {
        Self {
            inner: StartVerb(claims.clone()),
            claims,
            manifest,
            packs: Arc::new(TreesPackBackend(trees)),
        }
    }
}

impl Verb for CloudStartVerb {
    fn name(&self) -> &'static str {
        "start"
    }

    fn needs_the_tree_lease(&self) -> bool {
        false
    }

    fn run(&self, ctx: &Context, req: &Request) -> Reply {
        let mut reply = {
            let _step = crate::steps::during("leasing the cloud checkout and confirming the claim");
            self.inner.run(ctx, req)
        };
        if reply.exit != Exit::Success {
            return reply;
        }
        let session = req
            .session
            .clone()
            .or_else(|| self.claims.holder(&req.cwd).map(|(_, _, s)| s));
        let Some(held) = session.and_then(|s| self.claims.held_for_session(&s)) else {
            return reply;
        };

        let verdict = match run(ctx, &held, &self.manifest, self.packs.as_ref()) {
            Ok(verdict) => verdict,
            Err(error) => {
                let staging = &ctx.config.repository.staging;
                return crate::cloud_save::refused_fetch_reply(
                    &error,
                    &format!("reading {staging} for cloud checkout preflight"),
                );
            }
        };
        if verdict.passed() {
            if !reply.text.is_empty() && !reply.text.ends_with('\n') {
                reply.text.push('\n');
            }
            reply.text.push_str(&verdict.render());
            if let Some(Value::Object(ref mut map)) = reply.json {
                map.insert("preflight".to_owned(), verdict.json());
            }
            return reply;
        }

        let reason = format!("cloud preflight failed: {}", verdict.reasons().join("; "));
        let released = self.claims.release_session(
            ctx,
            &held.session,
            &held.ticket,
            &reason,
            verdict.release_cause(),
        );
        let mut text = verdict.render();
        text.push('\n');
        match &released {
            Ok(()) => {
                let _ = write!(text, "released {}: {reason}", held.ticket);
            }
            Err(error) => {
                let _ = write!(
                    text,
                    "release  failed for {}: {error} (reason: {reason})",
                    held.ticket
                );
            }
        }
        Reply {
            exit: Exit::CheckFailed,
            text,
            json: Some(json!({
                "preflight": verdict.json(),
                "released": released.is_ok(),
                "ticket": held.ticket,
                "reason": reason,
            })),
            handle: None,
        }
    }
}

#[cfg(test)]
#[path = "cloud_preflight_tests.rs"]
mod tests;
