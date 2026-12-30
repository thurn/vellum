//! What a landing's nextest command holds while its tests run.

use super::*;
use crate::build::{Use, try_outputs};
use crate::steps::{Kind, Steps, Work};
use ignite_core::traits::Yields;

const SHARED_CRATES: &str = r#"
[product.engine]
build = "cargo build"
compiles = true
inputs = ["src"]
outputs = ["target", "engine/out"]

[family.rs]
kind = "regression"
adapter = "nextest"
platforms = "any"
needs = ["engine"]
inputs = ["src"]
"#;

/// Asks which locks are free when a command starts, and again after its first test has ended.
struct Probe {
    script: Arc<ScriptLauncher>,
    dir: PathBuf,
    seen: Mutex<Vec<[bool; 3]>>,
}

impl Probe {
    /// Whether another product's build may start, one that deletes crates, and the build of the
    /// tests' own product.
    fn look(&self) {
        let free = |own: &str, how: &Use| {
            let outputs = ["target".to_owned(), own.to_owned()];
            try_outputs(&self.dir, Some(&outputs), how)
                .unwrap()
                .is_some()
        };
        let adds = Use::AddTo(vec!["target".to_owned()]);
        self.seen.lock().unwrap().push([
            free("client/out", &adds),
            free("client/out", &Use::Replace),
            free("engine/out", &adds),
        ]);
    }
}

impl Launcher for Probe {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        self.script.run(spec)
    }

    fn run_until(&self, spec: &CommandSpec, cancelled: &(dyn Fn() -> bool + Sync)) -> RunResult {
        assert!(!cancelled());
        self.look();
        // Writes the record of a test process.
        let result = self.script.run(spec);
        assert!(!cancelled());
        self.look();
        result
    }
}

/// The builds of other products had to wait until the last test of a landing's or retest's
/// command ended. They may start once the first test has run. A failed command that runs again
/// starts over.
#[test]
fn a_landing_or_retest_lets_other_products_build_once_its_tests_run() {
    for verb in ["land", "test"] {
        let mut world = world(SHARED_CRATES, &[], FakeHistory::default());
        *world.launcher.listing.lock().unwrap() = NEXTEST_LISTING.to_owned();
        *world.launcher.nextest_run.lock().unwrap() =
            "{\"type\":\"test\",\"event\":\"ok\",\"name\":\"core::core$a\"}\n".to_owned();
        let failed = "{\"type\":\"test\",\"event\":\"failed\",\"name\":\"core::core$a\"}\n";
        (world.launcher.nextest_failures.lock().unwrap()).push_back(failed.to_owned());
        let probe = Arc::new(Probe {
            script: world.launcher.clone(),
            dir: world.dir.clone(),
            seen: Mutex::default(),
        });
        world.ctx.launcher = probe.clone();
        let steps = Steps::new(world.ctx.clock.clone());
        let activity = steps.begin(Kind::Verb(verb.to_owned()), Work::default());
        let _entered = activity.enter();
        let run = run(&world, &["rs:core::a"]);
        assert_eq!(
            outcome(&run, "rs:core::a"),
            Outcome::Flaky,
            "{verb}: {run:?}"
        );
        let (compiling, testing) = ([false; 3], [true, false, false]);
        assert_eq!(
            *probe.seen.lock().unwrap(),
            [compiling, testing, compiling, testing],
            "{verb}"
        );
    }
}

/// Every command waits for its cores first. A build of another product runs meanwhile, and the
/// first one ends partway and leaves damaged crates.
struct Busy {
    script: Arc<ScriptLauncher>,
    dir: PathBuf,
    /// For each wait, whether the other product's build could start before the command asked
    /// for cores, while it waited, and once it had them.
    seen: Mutex<Vec<[bool; 3]>>,
}

impl Busy {
    fn builds_may_add(&self) -> bool {
        let outputs = ["target".to_owned(), "client/out".to_owned()];
        let how = Use::AddTo(vec!["target".to_owned()]);
        let tried = try_outputs(&self.dir, Some(&outputs), &how);
        tried.unwrap().is_some()
    }
}

impl Launcher for Busy {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        self.script.run(spec)
    }

    fn run_until_yielding(
        &self,
        spec: &CommandSpec,
        held: &dyn Yields,
        _: &(dyn Fn() -> bool + Sync),
    ) -> RunResult {
        let before = self.builds_may_add();
        held.give_up();
        let waiting = self.builds_may_add();
        let first = self.seen.lock().unwrap().is_empty();
        if first {
            crate::build::repair::mark_suspect(&self.dir.join("target"));
        }
        let starts = held.take_back();
        let granted = self.builds_may_add();
        self.seen.lock().unwrap().push([before, waiting, granted]);
        assert_eq!(starts, !first);
        if starts {
            return self.script.run(spec);
        }
        assert!(!held.wait_for_turn());
        RunResult {
            exit: None,
            output: PathBuf::new(),
            usage: Usage::default(),
            hung: false,
        }
    }
}

/// The shared crates were kept from other builds for as long as a check waited for cores. They
/// are lent now, and what a build left unfinished there is cleared before the check's Cargo runs.
#[test]
fn a_check_lends_the_shared_crates_while_it_waits_for_cores() {
    let mut world = world(SHARED_CRATES, &[], FakeHistory::default());
    fs::create_dir_all(world.dir.join("target")).unwrap();
    *world.launcher.listing.lock().unwrap() = NEXTEST_LISTING.to_owned();
    *world.launcher.nextest_run.lock().unwrap() =
        "{\"type\":\"test\",\"event\":\"ok\",\"name\":\"core::core$a\"}\n".to_owned();
    let busy = Arc::new(Busy {
        script: world.launcher.clone(),
        dir: world.dir.clone(),
        seen: Mutex::default(),
    });
    world.ctx.launcher = busy.clone();
    let steps = Steps::new(world.ctx.clock.clone());
    let activity = steps.begin(Kind::Verb("land".to_owned()), Work::default());
    let _entered = activity.enter();
    let run = run(&world, &["rs:core::a"]);
    assert_eq!(outcome(&run, "rs:core::a"), Outcome::Pass, "{run:?}");
    // The repair took every output alone, so the second command has none to lend.
    assert_eq!(
        *busy.seen.lock().unwrap(),
        [[false, true, false]],
        "{run:?}"
    );
    assert!(!crate::build::repair::is_suspect(&world.dir.join("target")));
}

/// Runs a check that compiles in its adapter, in `lint` and then in `target`. Notes at each step
/// whether a build may have either directory.
struct Adapter {
    script: Arc<ScriptLauncher>,
    dir: PathBuf,
    seen: Mutex<Vec<[bool; 2]>>,
}

impl Adapter {
    fn look(&self) {
        let free = |output: &str| {
            let outputs = [output.to_owned()];
            let tried = try_outputs(&self.dir, Some(&outputs), &Use::Replace);
            tried.unwrap().is_some()
        };
        let seen = [free("lint"), free("target")];
        self.seen.lock().unwrap().push(seen);
    }
}

impl Launcher for Adapter {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        self.script.run(spec)
    }

    fn run_until(&self, spec: &CommandSpec, cancelled: &(dyn Fn() -> bool + Sync)) -> RunResult {
        let done = (spec.env.iter()).find(|(name, _)| name == "IGNITE_OUTPUTS_DONE");
        let (_, done) = done.expect("the command is told where to write");
        assert!(!cancelled());
        self.look();
        fs::write(done, "lint\n").unwrap();
        assert!(!cancelled());
        self.look();
        self.script.run(spec)
    }
}

/// A check that compiles in its adapter kept each of its outputs until it ended, and the build
/// of another product waited for one it no longer used. When it runs again after a failure, it
/// holds them all again first.
#[test]
fn an_adapter_gives_back_an_output_it_has_finished_with() {
    let family = "[family.mods]\nkind = \"regression\"\nadapter = \"jsonl\"\n\
         platforms = \"any\"\nneeds = []\nlist = \"lister\"\nrun = \"runner {checks}\"\n\
         inputs = [\"src\"]\ncompiles_in_adapter = true\nadapter_outputs = [\"lint\", \"target\"]\n";
    let mut world = world(family, &[], FakeHistory::default());
    (world.launcher).script("mods:a", &[Some("fail"), Some("pass")]);
    *world.launcher.listing.lock().unwrap() = "{\"check\": \"mods:a\"}".to_owned();
    let adapter = Arc::new(Adapter {
        script: world.launcher.clone(),
        dir: world.dir.clone(),
        seen: Mutex::default(),
    });
    world.ctx.launcher = adapter.clone();
    let run = run(&world, &["mods:a"]);
    assert_eq!(outcome(&run, "mods:a"), Outcome::Flaky, "{run:?}");
    let (linting, testing) = ([false, false], [true, false]);
    assert_eq!(
        *adapter.seen.lock().unwrap(),
        [linting, testing, linting, testing]
    );
}
