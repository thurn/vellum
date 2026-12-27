//! What a landing's nextest command holds while its tests run.

use super::*;
use crate::build::{Use, try_outputs};
use crate::steps::{Kind, Steps, Work};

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
