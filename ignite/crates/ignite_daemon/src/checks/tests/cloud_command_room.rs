//! Disk space for check commands that write to a cloud checkout's build directories.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use super::*;
use crate::build::DiskRoom;
use crate::checks::command_room::CommandRoom;
use crate::steps::{Kind, Steps, Work};
use crate::trees::tests::Fixture;

const GB: u64 = ignite_core::capacity::BYTES_PER_GB;
/// What one compiling command adds: the two of 2026-12-23 wrote about 13 GB together.
const GROWTH: u64 = 7 * GB;

fn family(name: &str, compiles: bool) -> String {
    format!(
        "[family.{name}]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
         always = true\nneeds = []\ncompiles_in_adapter = {compiles}\nlist = \"lister\"\n\
         run = \"runner {{checks}}\"\ninputs = [\"src\"]\n"
    )
}

/// A volume whose free space falls by [`GROWTH`] for each incremental cache in `caches`. The
/// files themselves are small.
struct Volume {
    empty: u64,
    caches: PathBuf,
    targets: Vec<(PathBuf, u64)>,
    lowest: Mutex<u64>,
    readings: AtomicUsize,
    on_pause: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl DiskRoom for Volume {
    fn available(&self, _: &Path) -> Option<u64> {
        self.readings.fetch_add(1, Ordering::Relaxed);
        let caches = fs::read_dir(&self.caches).map_or(0, Iterator::count) as u64;
        let targets: u64 = self
            .targets
            .iter()
            .filter(|(path, _)| path.exists())
            .map(|(_, bytes)| bytes)
            .sum();
        let free = self.empty.saturating_sub(caches * GROWTH + targets);
        let mut lowest = self.lowest.lock().unwrap();
        *lowest = free.min(*lowest);
        Some(free)
    }

    fn pause(&self, _: Duration) {
        let next = self.on_pause.lock().unwrap().take();
        if let Some(release) = next {
            release();
        } else {
            // Long enough for a `git` that runs in the checkout to end.
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

/// Writes one incremental cache for each `runner` command of a check in `writes`. A command of
/// `endless` then goes on until it is ended.
struct Compiler {
    script: Arc<ScriptLauncher>,
    caches: PathBuf,
    writes: Vec<&'static str>,
    disk_filling: Mutex<Option<DiskFillingCheck>>,
}

#[derive(Clone)]
struct DiskFillingCheck {
    name: &'static str,
    others_done: Arc<Gate>,
    finish_after_reclaim: Option<PathBuf>,
}

impl Launcher for Compiler {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        self.run_until(spec, &|| false)
    }

    fn run_until(&self, spec: &CommandSpec, cancelled: &(dyn Fn() -> bool + Sync)) -> RunResult {
        let runs = |check: &str| spec.args[0] == "runner" && spec.args.iter().any(|a| a == check);
        let filling = self.disk_filling.lock().unwrap().clone();
        if let Some(check) = filling.filter(|check| runs(check.name)) {
            check.others_done.pass();
            for part in 0..2 {
                self.compile(&format!("endless-{part}"));
            }
            while !cancelled() {
                if check
                    .finish_after_reclaim
                    .as_ref()
                    .is_some_and(|path| !path.exists())
                {
                    return self.script.run(spec);
                }
                std::thread::yield_now();
            }
            return RunResult {
                exit: None,
                output: self.script.dir.join("ended"),
                usage: Usage::default(),
                hung: false,
            };
        }
        if let Some(check) = self.writes.iter().find(|check| runs(check)) {
            self.compile(&check.replace(':', "-"));
        }
        let result = self.script.run(spec);
        if spec.args[0] == "runner"
            && let Some(check) = &*self.disk_filling.lock().unwrap()
        {
            check.others_done.open();
        }
        result
    }
}

impl Compiler {
    fn compile(&self, unit: &str) {
        let session = self.caches.join(unit).join("s-1-2-3");
        fs::create_dir_all(&session).unwrap();
        fs::write(session.join("dep-graph.bin"), [1; 4096]).unwrap();
    }
}

struct Container {
    world: World,
    checkout: Fixture,
    tree: TreeId,
    volume: Arc<Volume>,
    compiler: Arc<Compiler>,
    reclaimable: BTreeSet<String>,
}

impl Container {
    fn new(manifest: &str, checks: &[&str], empty: u64, writes: Vec<&'static str>) -> Container {
        let mut world = world(manifest, &["src/a.py"], FakeHistory::default());
        // The gate of the live repository, which keeps its verdicts back until it ends.
        world.ctx.config.gate.zero_extra_builds = true;
        world.ctx.config.gate.stream_fail_fast = true;
        *world.launcher.listing.lock().unwrap() = checks
            .iter()
            .map(|check| format!("{{\"check\":\"{check}\"}}\n"))
            .collect::<Vec<_>>()
            .concat();
        let checkout = Fixture::checkout_only(1);
        let tree = checkout.lease("T.1", false).tree;
        world.git.set_tree_id(&checkout.repo, "tree-1");
        let outputs = ["target".to_owned()].into();
        checkout.trees.config().compiled_outputs.set(outputs);
        let caches = checkout.repo.join("target/debug/incremental");
        // Cleanup knows a profile directory by its fingerprint folder.
        fs::create_dir_all(checkout.repo.join("target/debug/.fingerprint")).unwrap();
        let compiler = Arc::new(Compiler {
            script: world.launcher.clone(),
            caches: caches.clone(),
            writes,
            disk_filling: Mutex::default(),
        });
        world.ctx.launcher = compiler.clone();
        let volume = Arc::new(Volume {
            empty,
            caches,
            targets: Vec::new(),
            lowest: Mutex::new(empty),
            readings: AtomicUsize::new(0),
            on_pause: Mutex::default(),
        });
        Container {
            world,
            checkout,
            tree,
            volume,
            compiler,
            reclaimable: BTreeSet::new(),
        }
    }

    #[cfg(unix)]
    fn add_target(&mut self, path: PathBuf, bytes: u64) {
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("output"), [1; 4096]).unwrap();
        Arc::get_mut(&mut self.volume)
            .unwrap()
            .targets
            .push((path, bytes));
    }

    #[cfg(unix)]
    fn add_outside_cache(&mut self, bytes: u64) -> PathBuf {
        use ignite_core::config::OutsideCache;

        let home = self.checkout.repo.with_file_name("worker-home");
        let output = home.join("targets/bench");
        self.add_target(output.clone(), bytes);
        self.checkout
            .trees
            .config()
            .outside_reclaim
            .set(Some(crate::trees::OutsideReclaim {
                home,
                caches: [(
                    "bench".to_owned(),
                    OutsideCache {
                        family: "counts".to_owned(),
                        home: "targets/bench".to_owned(),
                        lock: "bench.lock".to_owned(),
                    },
                )]
                .into(),
            }));
        output
    }

    /// The gate of one `ignite land`, in a verb process of its own.
    fn land(&self) -> GateRun {
        let world = &self.world;
        let checks = daemon(
            world,
            ignite_store::local::open_in_memory().unwrap(),
            FakeTrees::new(&self.checkout.repo, &["src/a.py"]),
        );
        let trees = &self.checkout.trees;
        checks.watch_room(CommandRoom::with_probe(
            trees,
            self.volume.clone(),
            10 * GB,
            self.reclaimable.clone(),
        ));
        let steps = Steps::new(world.ctx.clock.clone());
        let activity = steps.begin(Kind::Verb("land".to_owned()), Work::default());
        let _entered = activity.enter();
        let options = RunOptions {
            verb: "land".to_owned(),
            class: Class::Land,
            stage: RunStage::Gate,
            ..options(false)
        };
        checks.gate(&world.ctx, &self.tree, &options)
    }

    fn runs_of(&self, check: &str) -> usize {
        let commands = self.world.launcher.commands("runner");
        commands
            .iter()
            .filter(|args| args.iter().any(|arg| arg == check))
            .count()
    }
}

fn disk_line(gate: &GateRun) -> String {
    super::super::verbs::gate_lines(gate)
        .into_iter()
        .find_map(|(label, line)| (label == "disk").then_some(line))
        .expect("the reply says the disk was full")
}

#[test]
fn two_checks_that_compile_take_turns_and_the_first_ones_caches_make_room() {
    let manifest = [family("alpha", true), family("beta", true)].concat();
    let container = Container::new(
        &manifest,
        &["alpha:a", "beta:b"],
        12 * GB,
        vec!["alpha:a", "beta:b"],
    );
    let gate = container.land();
    assert!(gate.run.passed(), "{gate:?}");
    assert_eq!(
        (container.runs_of("alpha:a"), container.runs_of("beta:b")),
        (1, 1)
    );
    assert_eq!(*container.volume.lowest.lock().unwrap(), 12 * GB - GROWTH);
    // Whichever ran second had the other's caches deleted before it started.
    let caches = fs::read_dir(&container.volume.caches).unwrap();
    assert_eq!(caches.count(), 1);
}

#[test]
fn a_waiting_family_admits_on_peer_exit_without_reclaiming_warm_caches() {
    let container = Container::new("", &[], 19 * GB, Vec::new());
    container.compiler.compile("warm");
    let cache = container.volume.caches.join("warm");
    let room = Arc::new(CommandRoom::with_probe(
        &container.checkout.trees,
        container.volume.clone(),
        10 * GB,
        BTreeSet::new(),
    ));
    let admit = |family| room.admit(&container.tree, family, true, &[], &|| false);
    let alpha = admit("alpha").unwrap().unwrap();

    let steps = Steps::new(container.world.ctx.clock.clone());
    let activity = steps.begin(Kind::Verb("land".to_owned()), Work::default());
    let _entered = activity.enter();
    let waiting = activity.clone();
    let warm = cache.clone();
    *container.volume.on_pause.lock().unwrap() = Some(Box::new(move || {
        assert_eq!(
            waiting.view().waiting_for.as_deref(),
            Some("disk space for beta: the alpha check to finish")
        );
        assert!(
            warm.exists(),
            "cleanup ran while alpha held the reservation"
        );
        drop(alpha);
    }));

    assert!(admit("beta").unwrap().is_some());
    assert!(container.volume.on_pause.lock().unwrap().is_none());
    assert!(cache.exists());
}

#[test]
fn overlapping_compilers_do_not_each_claim_the_same_drop_in_free_space() {
    let container = Container::new("", &[], 26 * GB, Vec::new());
    let room = Arc::new(CommandRoom::with_probe(
        &container.checkout.trees,
        container.volume.clone(),
        10 * GB,
        BTreeSet::new(),
    ));
    let admit = |family| room.admit(&container.tree, family, true, &[], &|| false);
    let alpha = admit("alpha").unwrap().unwrap();
    let beta = admit("beta").unwrap().unwrap();
    container.compiler.compile("alpha");
    container.compiler.compile("beta");
    assert_eq!(
        container.volume.available(&container.checkout.repo),
        Some(12 * GB)
    );

    // This space fits only one compiler. The drop since the first two admissions is not evidence
    // that each writer has finished writing, even after one of them exits.
    // The first pause releases alpha. The next releases beta, with the free space unchanged.
    let volume = Arc::downgrade(&container.volume);
    *container.volume.on_pause.lock().unwrap() = Some(Box::new(move || {
        drop(alpha);
        *volume.upgrade().unwrap().on_pause.lock().unwrap() = Some(Box::new(move || drop(beta)));
    }));

    let gamma = admit("gamma").unwrap().unwrap();
    assert!(container.volume.on_pause.lock().unwrap().is_none());
    assert_eq!(
        container.volume.available(&container.checkout.repo),
        Some(12 * GB)
    );
    drop(gamma);
}

#[test]
fn a_gate_that_fills_the_disk_names_the_largest_directory_and_keeps_its_verdicts() {
    // `beta` compiles without saying so, as the `source` checks did.
    let manifest = [family("alpha", false), family("beta", false)].concat();
    let container = Container::new(&manifest, &["alpha:a", "beta:b"], 14 * GB, Vec::new());
    *container.compiler.disk_filling.lock().unwrap() = Some(DiskFillingCheck {
        name: "beta:b",
        others_done: Arc::default(),
        finish_after_reclaim: None,
    });
    let gate = container.land();
    assert!(!gate.run.passed());
    assert!(
        gate.has_incomplete(),
        "the change is not at fault: {gate:?}"
    );
    assert_eq!(outcome(&gate.run, "alpha:a"), Outcome::Pass);
    let line = disk_line(&gate);
    assert!(line.contains("0.0 GB was free"), "{line}");
    assert!(line.contains("target/debug/incremental ("), "{line}");

    // The next pass cleans up what the ended command wrote before it starts.
    *container.compiler.disk_filling.lock().unwrap() = None;
    let gate = container.land();
    assert!(gate.run.passed(), "{gate:?}");
    assert_eq!(gate.run.from_cache, 1);
    assert_eq!(container.runs_of("alpha:a"), 1);
    assert_eq!(container.runs_of("beta:b"), 1);
    assert!(!container.volume.caches.join("endless-0").exists());
}

#[test]
fn no_check_starts_on_a_full_disk_with_nothing_to_clean() {
    let container = Container::new(&family("alpha", false), &["alpha:a"], GB, Vec::new());
    fs::create_dir_all(container.checkout.repo.join("copies/base")).unwrap();
    fs::write(
        container.checkout.repo.join("copies/base/bin"),
        vec![1; 90_000],
    )
    .unwrap();
    let gate = container.land();
    assert_eq!(outcome(&gate.run, "alpha:a"), Outcome::Incomplete);
    assert_eq!(container.runs_of("alpha:a"), 0);
    let message = gate.run.failures[0].message.as_deref().unwrap();
    assert!(message.contains("disk space ran out: 1.0 GB"), "{message}");
    assert!(message.contains("copies/base ("), "{message}");
}

/// Configured outputs that are absent free nothing, so the volume is not read again for each
/// of them, and the check is refused as before.
#[test]
fn absent_outputs_add_no_readings_to_a_low_space_refusal() {
    let readings = |outputs: &[&str]| {
        let mut container = Container::new(&family("alpha", false), &["alpha:a"], GB, Vec::new());
        let outputs: BTreeSet<String> = outputs.iter().map(|&name| name.to_owned()).collect();
        container.reclaimable = outputs.clone();
        container
            .checkout
            .trees
            .config()
            .compiled_outputs
            .set(outputs);
        let gate = container.land();
        assert_eq!(outcome(&gate.run, "alpha:a"), Outcome::Incomplete);
        assert_eq!(container.runs_of("alpha:a"), 0);
        container.volume.readings.load(Ordering::Relaxed)
    };
    assert_eq!(readings(&["one", "two", "three"]), readings(&[]));
}

#[cfg(unix)]
#[test]
fn a_short_landing_reclaims_cold_outside_and_idle_checkout_targets_before_checks() {
    let mut container = Container::new(&family("alpha", false), &["alpha:a"], 3 * GB, Vec::new());
    let outside = container.add_outside_cache(GB / 2);
    let path = container.checkout.repo.clone();
    let client = path.join("client/target/debug");
    let clippy = path.join("engine/target/clippy");
    container.add_target(client.clone(), 5 * GB / 4);
    container.add_target(clippy.clone(), 3 * GB / 2);
    let active = path.join("active/debug");
    container.add_target(active.clone(), 0);
    container.reclaimable = ["active", "client/target/debug", "engine/target/clippy"]
        .map(str::to_owned)
        .into();
    let mut compiled = container.reclaimable.clone();
    compiled.insert("active/debug".to_owned());
    container
        .checkout
        .trees
        .config()
        .compiled_outputs
        .set(compiled);

    let _reader = crate::build::hold_outputs(
        &path,
        &["active/debug".to_owned()],
        &crate::build::Use::Read,
    )
    .unwrap();
    let gate = container.land();
    assert!(gate.run.passed(), "{gate:?}");
    assert_eq!(container.runs_of("alpha:a"), 1);
    assert!(!outside.exists());
    assert!(!client.exists());
    assert!(!clippy.exists());
    assert!(active.join("output").is_file());
}

/// Gives the client's output directory in `checkout` a program that is a hard link to the one in
/// the shared `target`, as Cargo does, and returns that directory.
#[cfg(unix)]
fn add_linked_client(checkout: &Path) -> PathBuf {
    let unit = checkout.join("target/debug/build/client");
    fs::create_dir_all(&unit).unwrap();
    fs::write(unit.join("client"), [1; 4096]).unwrap();
    let client = checkout.join("client/target/debug");
    fs::create_dir_all(&client).unwrap();
    fs::hard_link(unit.join("client"), client.join("client")).unwrap();
    client
}

/// Deleting the client's output would free nothing and make its next build link it again. The
/// lint target holds files of its own, so deleting that is what lets the checks start.
#[cfg(unix)]
#[test]
fn a_short_landing_and_its_rebased_pass_keep_an_output_of_hard_links() {
    let mut container = Container::new(&family("alpha", false), &["alpha:a"], 3 * GB, Vec::new());
    let client = add_linked_client(&container.checkout.repo);
    let clippy = container.checkout.repo.join("engine/target/clippy");
    container.add_target(clippy.clone(), 3 * GB / 2);
    container.reclaimable = ["client/target/debug", "engine/target/clippy"]
        .map(str::to_owned)
        .into();
    let compiled = &container.checkout.trees.config().compiled_outputs;
    compiled.set(container.reclaimable.clone());
    for (pass, version) in ["tree-1", "tree-2"].into_iter().enumerate() {
        let git = &container.world.git;
        git.set_tree_id(&container.checkout.repo, version);
        let gate = container.land();
        assert!(gate.run.passed(), "pass {pass}: {gate:?}");
        assert!(client.join("client").is_file());
        assert!(!clippy.exists());
    }
}

/// A command that reads the checkout keeps it from being trimmed, so the check looks for room
/// 30 times. It measures the output of hard links once, and is then refused.
#[cfg(unix)]
#[test]
fn a_full_disk_refuses_after_measuring_an_output_of_hard_links_once() {
    let mut container = Container::new(&family("alpha", false), &["alpha:a"], GB, Vec::new());
    let client = add_linked_client(&container.checkout.repo);
    container.reclaimable = ["client/target/debug".to_owned()].into();
    let trees = &container.checkout.trees;
    let compiled = &trees.config().compiled_outputs;
    compiled.set(["target", "client/target/debug"].map(str::to_owned).into());
    let reader = crate::trees::command_lock(&container.checkout.repo).unwrap();
    reader.lock_shared().unwrap();
    let room = Arc::new(CommandRoom::with_probe(
        trees,
        container.volume.clone(),
        10 * GB,
        container.reclaimable.clone(),
    ));
    let (admitted, scans) = crate::trees::tests::count_size_scans(|| {
        room.admit(&container.tree, "alpha", false, &[], &|| false)
    });
    let Err(error) = admitted else {
        panic!("a check started on a full disk");
    };
    assert!(error.to_string().contains("disk space ran out"), "{error}");
    assert_eq!(scans.iter().filter(|dir| **dir == client).count(), 1);
    assert!(client.join("client").is_file());
}

#[cfg(unix)]
#[test]
fn a_running_landing_reclaims_idle_targets_before_ending_a_check_for_low_disk() {
    let manifest = [family("alpha", false), family("beta", false)].concat();
    let mut container = Container::new(&manifest, &["alpha:a", "beta:b"], 17 * GB, Vec::new());
    container.checkout.record_pack();
    let outside = container.add_outside_cache(2 * GB);
    let clippy = container.checkout.repo.join("target/clippy");
    container.add_target(clippy.clone(), 2 * GB);
    container.reclaimable.insert("target/clippy".to_owned());
    container
        .checkout
        .trees
        .config()
        .compiled_outputs
        .set(["target", "target/clippy"].map(str::to_owned).into());
    *container.compiler.disk_filling.lock().unwrap() = Some(DiskFillingCheck {
        name: "beta:b",
        others_done: Arc::default(),
        finish_after_reclaim: Some(clippy.clone()),
    });

    let gate = container.land();
    assert!(gate.run.passed(), "{gate:?}");
    assert_eq!(container.runs_of("beta:b"), 1);
    assert!(!outside.exists());
    assert!(!clippy.exists());
    assert!(
        container
            .checkout
            .trees
            .has_deferred_outside(&container.tree, "counts")
    );
}
