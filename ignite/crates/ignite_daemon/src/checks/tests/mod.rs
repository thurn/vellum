//! The check runner against the fakes: a launcher that answers from a script, a fake hub, fake
//! builds and git, and a tree in a temporary directory.

mod after_master;
mod any_of;
mod budget;
mod check_inputs;
mod clippy_scope;
mod cloud_command_room;
mod cloud_cores;
mod cloud_room;
mod compile;
mod concurrency;
mod costs;
mod cut_off;
mod deferred_listings;
mod dependents;
mod digest_gate;
mod early_failures;
mod early_lints;
mod express;
mod fail_fast;
mod failed_commands;
mod flaky;
mod forced_program;
mod gate_inputs;
mod hardening;
mod held;
mod large_change;
mod left_whole;
mod listings;
mod more_failures;
pub(crate) use failed_commands::failing_runner;
pub(crate) use listings::{nextest_batches, nextest_overlapping_batches};
mod named;
mod named_scope;
mod names_alone;
mod native_repair;
mod native_turns;
mod observed;
mod package_listings;
mod plan;
mod refused_paths;
mod rekeyed;
mod replay_reasons;
mod repository_platforms;
mod rule_sample;
mod running_tests;
mod scope;
mod script_launcher;
mod stage;
mod staged_builds;
mod test_time_limit;
mod tip_families;
pub(crate) mod train;
mod train_gate;
mod tree_manifest;
pub(crate) use tree_manifest::candidate_recordings;
mod unmeasured;
mod verdict_store;
mod verdicts;

use ignite_core::protocol::hub::RunStage;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use ignite_core::config::{Config, Os};
use ignite_core::fakes::{FakeBuilds, FakeClock, FakeGit, FakeHub};
use ignite_core::ids::{CheckName, Commit, MachineId, Oid, TreeId};
use ignite_core::inputs::CrateGraph;
use ignite_core::manifest::Manifest;
use ignite_core::protocol::client::{Exit, Request};
use ignite_core::protocol::hub::{
    AreaStats, CheckState, CheckStats, CheckStatsReply, NewResult, ResultKey,
};
use ignite_core::protocol::{Class, Outcome, Usage};
use ignite_core::time::Timestamp;
use ignite_core::traits::{CommandSpec, Hub, Launcher, Result, RunResult};

use super::*;
use crate::server::{Context, Verb};
use crate::{build::CargoScope, cache::ResultCache};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

/// A fresh directory under the system's temporary directory.
fn temp_dir() -> PathBuf {
    let n = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let dir = ignite_core::test_files::temp_dir()
        .join(format!("ignite-checks-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Answers `lister` with the listing, `runner <checks>` by writing each check's next scripted
/// outcome (a pass when nothing is scripted, nothing for `None`) to `IGNITE_RESULTS`, and
/// cargo-nextest's commands with their scripted output. `cannot-run` writes an incomplete line
/// with that reason; `unkeyed-pass` and `unkeyed-fail` mark the outcome `unkeyed`; `hang` writes nothing and makes the run end as hung.
#[derive(Default)]
struct ScriptLauncher {
    dir: PathBuf,
    listing: Mutex<String>,
    list_exit: Mutex<i32>,
    outcomes: Mutex<HashMap<String, VecDeque<Option<&'static str>>>>,
    nextest_run: Mutex<String>,
    /// Outputs that the next cargo-nextest runs fail with, exit code 101, one each, as when
    /// their Cargo build fails.
    nextest_failures: Mutex<VecDeque<String>>,
    /// What a cargo-nextest run's tests record as opened, in the directory `IGNITE_READS` names.
    nextest_reads: Mutex<String>,
    runs: Mutex<Vec<CommandSpec>>,
    runner_usage: Mutex<VecDeque<Usage>>,
    files: AtomicU64,
    /// Called when a family's `run` command starts, to change the tree under it.
    on_run: Mutex<Option<Box<dyn Fn() + Send>>>,
    /// The exit code of each family's `run` command.
    runner_exit: Mutex<i32>,
    /// A check whose `run` command waits until the gate opens, to keep its family running.
    held: Mutex<Option<(String, Arc<Gate>)>>,
    /// An argument of a family's `list` command that waits until the gate opens.
    held_list: Mutex<Option<(String, Arc<Gate>)>>,
    /// The history file each listing read, which is removed when the run ends.
    histories: Mutex<Vec<serde_json::Value>>,
    /// Whether no other command of the machine waits for cores.
    cores_free: std::sync::atomic::AtomicBool,
}

/// A gate a held run waits at until the test opens it.
#[derive(Default)]
struct Gate {
    open: Mutex<bool>,
    opened: std::sync::Condvar,
}

impl Gate {
    fn open(&self) {
        *self.open.lock().unwrap() = true;
        self.opened.notify_all();
    }

    fn pass(&self) {
        let mut open = self.open.lock().unwrap();
        while !*open {
            open = self.opened.wait(open).unwrap();
        }
    }
}

impl ScriptLauncher {
    fn script(&self, check: &str, outcomes: &[Option<&'static str>]) {
        let mut scripted = self.outcomes.lock().unwrap();
        scripted.insert(check.to_owned(), outcomes.iter().copied().collect());
    }

    fn commands(&self, program: &str) -> Vec<Vec<String>> {
        let runs = self.runs.lock().unwrap();
        runs.iter()
            .filter(|s| s.args[0] == program)
            .map(|s| s.args.clone())
            .collect()
    }
}

impl Launcher for ScriptLauncher {
    fn cores_wanted(&self) -> bool {
        !self.cores_free.load(Ordering::SeqCst)
    }

    fn run(&self, spec: &CommandSpec) -> RunResult {
        self.runs.lock().unwrap().push(spec.clone());
        let mut exit = Some(0);
        let mut hung = false;
        let text = match spec.args[0].as_str() {
            "groups" => spec.args[1].clone(),
            "lister" => {
                let held = self.held_list.lock().unwrap().clone();
                if let Some((argument, gate)) = held
                    && spec.args[1..].contains(&argument)
                {
                    gate.pass();
                }
                exit = Some(*self.list_exit.lock().unwrap());
                self.discovery(spec)
            }
            // A `list` command that always fails.
            "broken" => {
                exit = Some(1);
                String::new()
            }
            "runner" => {
                let held = self.held.lock().unwrap().clone();
                if let Some((check, gate)) = held
                    && spec.args[1..].contains(&check)
                {
                    gate.pass();
                }
                if let Some(hook) = self.on_run.lock().unwrap().as_ref() {
                    hook();
                }
                hung = self.run_jsonl(spec);
                exit = Some(*self.runner_exit.lock().unwrap());
                String::new()
            }
            "cargo" if spec.args[2] == "list" => self.listing.lock().unwrap().clone(),
            "cargo" => {
                // A real run's test runner appends one unit per test process to the file.
                if let Some((_, file)) = spec.env.iter().find(|(k, _)| k == crate::wrap::UNITS_ENV)
                {
                    let unit = "{\"crate\":\"core\",\"mode\":\"run\",\"instructions\":5.0e8,\"cpu_s\":0.25,\"rebuilt\":false}\n";
                    fs::write(file, unit).unwrap();
                }
                if let Some((_, dir)) = spec.env.iter().find(|(k, _)| k == run_reads::READS_ENV) {
                    fs::write(
                        Path::new(dir).join("1"),
                        &*self.nextest_reads.lock().unwrap(),
                    )
                    .unwrap();
                }
                if let Some(failure) = self.nextest_failures.lock().unwrap().pop_front() {
                    exit = Some(101);
                    hung = failure.contains("\nignite: stopped: ");
                    failure
                } else {
                    self.nextest_run.lock().unwrap().clone()
                }
            }
            _ => String::new(),
        };
        let n = self.files.fetch_add(1, Ordering::Relaxed);
        let output = self.dir.join(format!("output-{n}.txt"));
        fs::write(&output, text).unwrap();
        if hung {
            exit = None;
        }
        RunResult {
            exit,
            output,
            usage: (spec.args[0] == "runner")
                .then(|| self.runner_usage.lock().unwrap().pop_front())
                .flatten()
                .unwrap_or(Usage {
                    wall_s: 1.0,
                    cpu_s: 2.0,
                    instructions: Some(6_000_000_000),
                    ..Usage::default()
                }),
            hung,
        }
    }
}

struct FakeTrees {
    dir: PathBuf,
    head: Commit,
    changed: Vec<String>,
    deleted: Vec<String>,
    /// The tracked files; the default three when empty.
    tracked: Vec<String>,
    graph: CrateGraph,
}

impl FakeTrees {
    fn new(dir: &Path, changed: &[&str]) -> FakeTrees {
        FakeTrees {
            dir: dir.to_path_buf(),
            head: Commit::new("abc1234").unwrap(),
            changed: changed.iter().map(|s| (*s).to_owned()).collect(),
            deleted: Vec::new(),
            tracked: Vec::new(),
            graph: CrateGraph::default(),
        }
    }
}

impl TreeSource for FakeTrees {
    fn tree_of(&self, cwd: &Path) -> Option<TreeId> {
        cwd.starts_with(&self.dir)
            .then(|| TreeId::new("tree-01").unwrap())
    }

    fn path(&self, _tree: &TreeId) -> Option<PathBuf> {
        Some(self.dir.clone())
    }

    /// The version in the tree's `toolchain` file, as rustup selects one, where a test writes
    /// it. The version `missing` is not installed.
    fn toolchain(&self, path: &Path) -> Result<Option<String>> {
        match std::fs::read_to_string(path.join("toolchain")) {
            Ok(version) if version == "missing" => {
                Err(Error::Invalid("the compiler is not installed".to_owned()))
            }
            Ok(version) => Ok(Some(version)),
            Err(_) => Ok(Some("1.0".to_owned())),
        }
    }

    fn tracked(&self, _path: &Path) -> Result<Vec<String>> {
        if !self.tracked.is_empty() {
            return Ok(self.tracked.clone());
        }
        Ok(vec![
            "src/a.py".to_owned(),
            "data/core.json".to_owned(),
            "game_rules/tests/entering.rs".to_owned(),
        ])
    }

    fn crate_graph(&self, _: &Path, _: &[String], _: &CargoScope) -> Result<CrateGraph> {
        Ok(self.graph.clone())
    }

    fn head(&self, _path: &Path) -> Result<Commit> {
        Ok(self.head.clone())
    }

    fn changes(&self, _path: &Path, _base: &str) -> Result<ignite_git::changed::WorktreeChanges> {
        // A first path of `<error>` stands for a tree git cannot compare with the base.
        if self.changed.first().is_some_and(|p| p == "<error>") {
            return Err(ignite_core::traits::Error::Io("git failed".to_owned()));
        }
        Ok(ignite_git::changed::WorktreeChanges {
            paths: self.changed.clone(),
            deleted: self.deleted.clone(),
            ..Default::default()
        })
    }
}

#[derive(Default)]
struct FakeHistory {
    signals: Arc<Mutex<Option<ignite_core::score::shares::StageHistory>>>,
    /// How often the discovery signals were asked for.
    stage_reads: Arc<std::sync::atomic::AtomicUsize>,
    replies: BTreeMap<String, CheckStatsReply>,
    fixes: BTreeMap<String, Vec<ignite_core::protocol::hub::CheckFix>>,
    fail_stats: BTreeSet<String>,
    /// The family of each record read.
    asked: Arc<Mutex<Vec<String>>>,
}

impl CheckHistory for FakeHistory {
    fn states(&self, checks: &BTreeSet<CheckName>) -> Result<BTreeMap<CheckName, CheckState>> {
        let records = self.replies.values().flat_map(|reply| &reply.checks);
        Ok(records
            .filter(|record| checks.contains(&record.check))
            .map(|record| (record.check.clone(), record.state))
            .collect())
    }

    fn stage_history(&self, _family: &str) -> Option<ignite_core::score::shares::StageHistory> {
        self.stage_reads
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.signals.lock().unwrap().clone()
    }

    fn build_report(&self, family: &str) -> Result<ignite_core::protocol::builds::BuildReport> {
        use ignite_core::protocol::builds::{BuildCost, BuildReport};
        Ok(BuildReport {
            products: vec![format!("{family}-deps")],
            reasons: vec![BuildCost {
                reason: "edited-package".to_owned(),
                builds: 2,
                cpu_s: 3.25,
                recent_operation_id: Some("a53c5ffa-6c83-433a-bc85-34218baa0c40".to_owned()),
            }],
            ..BuildReport::default()
        })
    }

    fn fix_outcomes(&self, check: &str) -> Result<Vec<ignite_core::protocol::hub::CheckFix>> {
        Ok(self.fixes.get(check).cloned().unwrap_or_default())
    }

    fn product_fixes(&self) -> Result<Vec<ignite_core::protocol::hub::CheckFix>> {
        Ok(self.fixes.values().flatten().cloned().collect())
    }

    fn stats(&self, family: &str) -> Result<CheckStatsReply> {
        self.asked.lock().unwrap().push(family.to_owned());
        if self.fail_stats.contains(family) {
            return Err(Error::Io(format!("hub unreachable for {family}")));
        }
        Ok(self
            .replies
            .get(family)
            .cloned()
            .unwrap_or(CheckStatsReply {
                startup_billions: None,
                startup_cpu_s: None,
                family: family.to_owned(),
                family_rate: 0.0,
                runs: None,
                checks: Vec::new(),
            }))
    }
}

const MANIFEST: &str = r#"
[product.deps]
build = "make deps"
inputs = ["src"]
outputs = ["out"]

[family.unit]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["deps"]
list = "lister"
run = "runner {checks}"
inputs = ["src"]

[family.rs]
kind = "regression"
adapter = "nextest"
platforms = ["macos"]
needs = ["deps"]
inputs = ["src"]
"#;

struct World {
    ctx: Context,
    checks: Arc<Checks>,
    hub: Arc<FakeHub>,
    builds: Arc<FakeBuilds>,
    launcher: Arc<ScriptLauncher>,
    git: Arc<FakeGit>,
    dir: PathBuf,
}

fn world(manifest: &str, changed: &[&str], history: FakeHistory) -> World {
    let dir = temp_dir();
    let config = Config::parse(
        "ignite.toml",
        r#"
        [repository]
        remote = "origin"
        staging = "staging"
        master = "master"
        trees = "trees"
        checks = "checks"
        [hub]
        url = "http://localhost:1"
        project = "test"
        [gate]
        threshold = 0.004
        seconds = 60
        [machine.local]
        ticket_trees = 1
        landing_trees = 1
        "#,
    )
    .unwrap();
    let hub = Arc::new(FakeHub::default());
    let builds = Arc::new(FakeBuilds::default());
    let git = Arc::new(FakeGit::default());
    git.set_object("src", Oid::new("a".repeat(40)).unwrap());
    git.set_tip("staging", Commit::new("ba5e123").unwrap());
    let launcher = Arc::new(ScriptLauncher {
        dir: dir.clone(),
        ..ScriptLauncher::default()
    });
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let machine = MachineId::new("m-1").unwrap();
    let ctx = Context {
        config,
        repo: dir.clone(),
        machine: machine.clone(),
        clock: clock.clone(),
        hub: hub.clone(),
        git: git.clone(),
        launcher: launcher.clone(),
        builds: builds.clone(),
        session: None,
        tree: None,
    };
    let manifest =
        Manifest::from_files(&[(PathBuf::from("checks/test.toml"), manifest.to_owned())]).unwrap();
    let settings = CheckSettings {
        manifest,
        declared: std::collections::BTreeSet::new(),
        os: Os::Macos,
        families: None,
        tip_families: None,
        hostname: "local".to_owned(),
        toolchain: "1.0".to_owned(),
        outputs: dir.join("results"),
        cores: 4,
        growing_cores: 6,
        nextest_list_cores: 3,
        ignite: "test".to_owned(),
        ignite_exe: {
            // On Windows the shims are links to this file, so it has to exist.
            let exe = dir.join("ignite-exe");
            fs::write(&exe, "program").unwrap();
            exe
        },
        shims: dir.join("shims"),
    };
    let cache = ResultCache::new(
        ignite_store::local::open_in_memory().unwrap(),
        hub.clone(),
        machine,
        clock,
    );
    let trees = FakeTrees::new(&dir, changed);
    let checks = Arc::new(Checks::new(
        settings,
        cache,
        Box::new(trees),
        Box::new(history),
    ));
    World {
        ctx,
        checks,
        hub,
        builds,
        launcher,
        git,
        dir,
    }
}

/// Another daemon on this world's machine, hub, builds and launcher: with its own memory, the
/// local database `local`, and a tree that `trees` describes. A daemon restarted on the same
/// machine reopens the same local database.
fn daemon(world: &World, local: rusqlite::Connection, trees: FakeTrees) -> Arc<Checks> {
    let cache = ResultCache::new(
        local,
        world.hub.clone(),
        world.ctx.machine.clone(),
        world.ctx.clock.clone(),
    );
    Arc::new(Checks::new(
        world.checks.settings.clone(),
        cache,
        Box::new(trees),
        Box::new(FakeHistory::default()),
    ))
}

fn jsonl_world() -> World {
    let world = world(MANIFEST, &[], FakeHistory::default());
    // The listing also holds a cargo-nextest listing, for the manifest's Rust family, which
    // must list at least one test.
    *world.launcher.listing.lock().unwrap() =
        format!("{{\"check\": \"unit:a\"}}\n{{\"check\": \"unit:b\"}}\n{NEXTEST_LISTING}\n");
    world
}

pub(crate) fn tip_test_runner() -> (Context, Arc<Checks>) {
    let world = jsonl_world();
    (world.ctx, world.checks)
}

#[allow(clippy::type_complexity)]
pub(crate) fn tip_test_world(
    manifest: &str,
    tracked: &[&str],
    listing: &str,
) -> (
    Context,
    Arc<Checks>,
    Arc<FakeGit>,
    Arc<FakeHub>,
    Arc<FakeBuilds>,
) {
    let world = world(manifest, tracked, FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = listing.to_owned();
    (world.ctx, world.checks, world.git, world.hub, world.builds)
}

fn name(text: &str) -> CheckName {
    CheckName::new(text).unwrap()
}

pub(crate) fn options(rerun: bool) -> RunOptions {
    RunOptions {
        verb: "test".to_owned(),
        class: Class::Agent,
        stage: RunStage::Agent,
        rerun,
        ticket: None,
        session: None,
        reserve: None,
    }
}

fn run(world: &World, names: &[&str]) -> CheckRun {
    let names: Vec<CheckName> = names.iter().map(|n| name(n)).collect();
    let tree = TreeId::new("tree-01").unwrap();
    world.checks.run(&world.ctx, &tree, &names, &options(false))
}

fn outcome(run: &CheckRun, check: &str) -> Outcome {
    run.outcomes
        .iter()
        .find(|(c, _)| c.as_str() == check)
        .map(|(_, o)| *o)
        .unwrap()
}

/// The result key of `check` in this world's tree.
fn key_of(world: &World, check: &str) -> ResultKey {
    let mut probe = CheckRun::default();
    let tree = world
        .checks
        .open(&world.ctx, &TreeId::new("tree-01").unwrap())
        .unwrap()
        .1;
    let family = name(check).family().to_owned();
    let prepared = world
        .checks
        .prepare(&world.ctx, &tree, &[&family], &options(false), &mut probe);
    let keyed = prepared[0]
        .keyed
        .iter()
        .find(|k| k.listed.check.as_str() == check)
        .unwrap();
    keyed.key.clone()
}

/// What the hub and the local copy hold for `check`'s key in this world.
fn cached(world: &World, check: &str) -> Option<Outcome> {
    world.checks.cache().lookup(&[key_of(world, check)])[0]
        .as_ref()
        .map(|r| r.outcome)
}

mod cache_behavior;
mod split_commands;

const NEXTEST_LISTING: &str = r#"{"rust-suites": {"core": {"binary-id": "core", "binary-name": "core", "package-name": "core", "testcases": {"a": {"ignored": false, "filter-match": {"status": "matches"}}}}}}"#;

#[test]
fn a_cached_nextest_family_neither_builds_nor_lists_again() {
    let world = world(MANIFEST, &[], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = NEXTEST_LISTING.to_owned();
    *world.launcher.nextest_run.lock().unwrap() =
        "{\"type\":\"test\",\"event\":\"ok\",\"name\":\"core::core$a\"}\n".to_owned();
    let first = run(&world, &["rs:core::a"]);
    assert!(first.passed(), "{first:?}");
    let launched = world.launcher.runs.lock().unwrap().len();
    let builds = world.builds.requests().len();
    assert_eq!(
        world.builds.requests()[1].2,
        ["core"],
        "the run builds its package"
    );

    let second = run(&world, &["rs:core::a"]);
    assert_eq!(second.from_cache, 1);
    assert_eq!(world.launcher.runs.lock().unwrap().len(), launched);
    assert_eq!(world.builds.requests().len(), builds);
}

#[test]
fn package_inputs_enter_only_their_own_packages_keys() {
    // The Rust family is the manifest's last table, so this extends it.
    let manifest = format!("{MANIFEST}\n[family.rs.package_inputs]\ncore = [\"data/core.json\"]\n");
    let world = world(&manifest, &[], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = NEXTEST_LISTING.replace(
        "}}}}}}",
        "}}}}, \"other\": {\"binary-id\": \"other\", \"binary-name\": \"other\", \
         \"package-name\": \"other\", \"testcases\": {\"b\": {\"ignored\": false, \
         \"filter-match\": {\"status\": \"matches\"}}}}}}",
    );
    world
        .git
        .set_object("data/core.json", Oid::new("c".repeat(40)).unwrap());
    let core = key_of(&world, "rs:core::a");
    let other = key_of(&world, "rs:other::b");

    world
        .git
        .set_object("data/core.json", Oid::new("d".repeat(40)).unwrap());
    assert_ne!(key_of(&world, "rs:core::a"), core);
    assert_eq!(key_of(&world, "rs:other::b"), other);
}

#[test]
fn test_resolves_names_by_substring_and_pattern() {
    let world = jsonl_world();
    let request = |args: &[&str]| Request {
        verb: "test".to_owned(),
        args: args.iter().map(|s| (*s).to_owned()).collect(),
        cwd: world.dir.join("sub"),
        session: None,
        wait_s: 1,
        pid: None,
    };
    let verb = TestVerb {
        checks: world.checks.clone(),
        express: None,
    };
    let reply = verb.run(&world.ctx, &request(&["--all-matches", "it:b"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(world.launcher.commands("runner")[0][1..], ["unit:b"]);
    let reply = verb.run(&world.ctx, &request(&["u*:?"]));
    assert_eq!(
        reply.text,
        "listed   nothing listed afresh, 1 kept\nran      2 checks: all passed (1 from cache)\n"
    );
    // Every family's listing is kept by now, so a name that matches none is refused with a
    // hint and nothing is listed or built again.
    let listers = world.launcher.commands("lister").len();
    let runners = world.launcher.commands("runner").len();
    let reply = verb.run(&world.ctx, &request(&["nothing", "built_line"]));
    assert_eq!(reply.exit, Exit::Usage);
    assert!(
        reply
            .text
            .starts_with("no check matches nothing, built_line\nchecks are named <family>:<check>"),
        "{}",
        reply.text
    );
    assert_eq!(world.launcher.commands("lister").len(), listers);
    assert_eq!(world.launcher.commands("runner").len(), runners);
}

#[test]
fn test_finds_a_bare_name_in_a_familys_newest_listing_after_its_inputs_change() {
    let world = jsonl_world();
    let request = |args: &[&str]| Request {
        verb: "test".to_owned(),
        args: args.iter().map(|s| (*s).to_owned()).collect(),
        cwd: world.dir.join("sub"),
        session: None,
        wait_s: 1,
        pid: None,
    };
    let verb = TestVerb {
        checks: world.checks.clone(),
        express: None,
    };
    let reply = verb.run(&world.ctx, &request(&["--all-matches", "it:b"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    // A change to a file every family reads, as a change to one card is in a game's checkout,
    // leaves no family with a kept listing for the tree's inputs.
    world
        .git
        .set_object("src", Oid::new("e".repeat(40)).unwrap());
    let listers = world.launcher.commands("lister").len();
    let cargo = world.launcher.commands("cargo").len();
    let reply = verb.run(&world.ctx, &request(&["--all-matches", "it:b"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        world.launcher.commands("lister").len(),
        listers + 1,
        "the family whose newest listing holds the check is listed again"
    );
    assert_eq!(
        world.launcher.commands("cargo").len(),
        cargo,
        "the Rust family, whose newest listing holds no such check, is neither listed nor run"
    );
    // A name no listing holds may name a check added since, so every family without a kept
    // listing for the tree's inputs is listed to find out.
    let reply = verb.run(&world.ctx, &request(&["zzz"]));
    assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
    assert!(world.launcher.commands("cargo").len() > cargo);
}

/// A name no listing holds is refused at once, without listing a family again, when it cannot
/// name a check added since: its prefix is shaped like a family's name but names none, or it is
/// a test name, or a `::` path to one, that no file of the tree holds. A test name that a file
/// holds, such as a test the branch has just written, still lists every family that could hold
/// it.
#[test]
fn test_refuses_a_name_that_cannot_name_a_new_check_without_listing() {
    let world = jsonl_world();
    let request = |args: &[&str]| Request {
        verb: "test".to_owned(),
        args: args.iter().map(|s| (*s).to_owned()).collect(),
        cwd: world.dir.join("sub"),
        session: None,
        wait_s: 1,
        pid: None,
    };
    let verb = TestVerb {
        checks: world.checks.clone(),
        express: None,
    };
    let reply = verb.run(&world.ctx, &request(&["--all-matches", "it:b"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    // No family keeps a listing for the new inputs, so a new word would list them all.
    world
        .git
        .set_object("src", Oid::new("e".repeat(40)).unwrap());
    let init = std::process::Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(&world.dir)
        .status()
        .unwrap();
    assert!(init.success());
    fs::create_dir_all(world.dir.join("src")).unwrap();
    fs::write(
        world.dir.join("src/lib.rs"),
        "#[test]\nfn a_test_written_on_the_branch() {}\n",
    )
    .unwrap();
    let listers = world.launcher.commands("lister").len();
    let cargo = world.launcher.commands("cargo").len();

    for (word, reason) in [
        ("rust-test:b", "no family is named rust-test"),
        (
            "a_test_nobody_wrote",
            "no file in the tree holds a_test_nobody_wrote",
        ),
        (
            "lib::tests::a_test_nobody_wrote",
            "no file in the tree holds a_test_nobody_wrote",
        ),
    ] {
        let reply = verb.run(&world.ctx, &request(&[word]));
        assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
        assert!(
            reply.text.starts_with(&format!(
                "no check matches {word}\nno listing on this machine holds it, and {reason}; "
            )),
            "{}",
            reply.text
        );
        assert_eq!(world.launcher.commands("lister").len(), listers, "{word}");
        assert_eq!(world.launcher.commands("cargo").len(), cargo, "{word}");
    }

    let reply = verb.run(&world.ctx, &request(&["a_test_written_on_the_branch"]));
    assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
    assert!(
        world.launcher.commands("lister").len() > listers,
        "a name a file holds lists the families again"
    );
    assert_eq!(
        world.launcher.commands("cargo").len(),
        cargo,
        "except the Rust family, none of whose packages holds the file"
    );
}

#[test]
fn test_reports_when_computed_key_differs_from_tip_failure() {
    let world = jsonl_world();
    let head = world.checks.trees.head(&world.dir).unwrap();
    world.hub.set_tip_failures(
        head,
        vec![ResultKey {
            check: CheckName::new("unit:a").unwrap(),
            hash: InputHash::new("f".repeat(64)).unwrap(),
            platform: None,
        }],
    );
    let verb = TestVerb {
        checks: world.checks.clone(),
        express: None,
    };
    let request = Request {
        verb: "test".to_owned(),
        args: vec!["unit:a".to_owned()],
        cwd: world.dir.clone(),
        session: None,
        wait_s: 1,
        pid: None,
    };
    let reply = verb.run(&world.ctx, &request);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply.text.contains("tip key")
            && reply.text.contains("ffffffffffff")
            && reply
                .text
                .contains("a pass here does not clear that tip failure"),
        "expected tip key mismatch warning, got:\n{}",
        reply.text
    );
}
