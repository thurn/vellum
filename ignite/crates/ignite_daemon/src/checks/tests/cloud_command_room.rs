//! Disk space for check commands that write to a cloud checkout's build directories.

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
    lowest: Mutex<u64>,
}

impl DiskRoom for Volume {
    fn available(&self, _: &Path) -> Option<u64> {
        let caches = fs::read_dir(&self.caches).map_or(0, Iterator::count) as u64;
        let free = self.empty.saturating_sub(caches * GROWTH);
        let mut lowest = self.lowest.lock().unwrap();
        *lowest = free.min(*lowest);
        Some(free)
    }

    fn pause(&self, _: Duration) {
        // Long enough for a `git` that runs in the checkout to end.
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Writes one incremental cache for each `runner` command of a check in `writes`. A command of
/// `endless` then goes on until it is ended.
struct Compiler {
    script: Arc<ScriptLauncher>,
    caches: PathBuf,
    writes: Vec<&'static str>,
    endless: Mutex<Option<(&'static str, Arc<Gate>)>>,
}

impl Launcher for Compiler {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        self.run_until(spec, &|| false)
    }

    fn run_until(&self, spec: &CommandSpec, cancelled: &(dyn Fn() -> bool + Sync)) -> RunResult {
        let runs = |check: &str| spec.args[0] == "runner" && spec.args.iter().any(|a| a == check);
        let endless = self.endless.lock().unwrap().clone();
        if let Some((_, others_done)) = endless.filter(|(check, _)| runs(check)) {
            others_done.pass();
            for part in 0..2 {
                self.compile(&format!("endless-{part}"));
            }
            while !cancelled() {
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
            && let Some((_, others_done)) = &*self.endless.lock().unwrap()
        {
            others_done.open();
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
            endless: Mutex::default(),
        });
        world.ctx.launcher = compiler.clone();
        let volume = Arc::new(Volume {
            empty,
            caches,
            lowest: Mutex::new(empty),
        });
        Container {
            world,
            checkout,
            tree,
            volume,
            compiler,
        }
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
        checks.watch_room(CommandRoom::with_probe(trees, self.volume.clone(), 10 * GB));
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
fn a_gate_that_fills_the_disk_names_the_largest_directory_and_keeps_its_verdicts() {
    // `beta` compiles without saying so, as the `source` checks did.
    let manifest = [family("alpha", false), family("beta", false)].concat();
    let container = Container::new(&manifest, &["alpha:a", "beta:b"], 14 * GB, Vec::new());
    *container.compiler.endless.lock().unwrap() = Some(("beta:b", Arc::default()));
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
    *container.compiler.endless.lock().unwrap() = None;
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
