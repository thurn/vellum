//! A cloud session's command that died with its container: the repeat takes over what it passed.

use super::*;
use crate::checks::cut_off::{BATCH_ENV, passed_since};
use crate::supervise::SpecFile;

/// [`jsonl_world`] in a cloud container, whose runs are in `runs` as a supervisor leaves them.
fn container() -> World {
    let mut world = jsonl_world();
    world.ctx.machine = MachineId::new("cloud-cse_0123456789abcdefghijKLMN").unwrap();
    world
}

/// Runs `names` until the container dies in the middle of the command, which has by then
/// written `output` to its log: the runner's thread ends without storing anything. The spec
/// of each command, and its log, are in its run directory.
fn die_running(world: &World, names: &[&str], output: &str) {
    let launcher = Arc::new(DyingLauncher {
        script: world.launcher.clone(),
        runs: world.dir.join("runs"),
        output: output.to_owned(),
        stopped: false,
    });
    let ctx = Context {
        launcher,
        ..world.ctx.clone()
    };
    // The dead runner's own memory and database: only the container's files are left.
    let runner = daemon(
        world,
        ignite_store::local::open_in_memory().unwrap(),
        FakeTrees::new(&world.dir, &[]),
    );
    let names: Vec<CheckName> = names.iter().map(|n| name(n)).collect();
    let died = std::thread::spawn(move || {
        let tree = TreeId::new("tree-01").unwrap();
        runner.run(&ctx, &tree, &names, &options(false))
    });
    assert!(died.join().is_err(), "the runner died with its container");
}

struct DyingLauncher {
    script: Arc<ScriptLauncher>,
    runs: PathBuf,
    output: String,
    /// The command is stopped by its own activity instead, as when a landing's turn ends, and
    /// its runner lives on.
    stopped: bool,
}

impl Launcher for DyingLauncher {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        if !spec.env.iter().any(|(name, _)| name == BATCH_ENV) {
            return self.script.run(spec);
        }
        let dir = self.runs.join("1");
        fs::create_dir_all(&dir).unwrap();
        let file = SpecFile {
            args: spec.args.clone(),
            cwd: spec.cwd.clone(),
            tree_path: None,
            env: spec.env.clone(),
            queued_s: 0.0,
            jobserver: None,
            build_jobs: None,
            hang_limit_s: None,
            grant: None,
        };
        fs::write(dir.join("spec.json"), serde_json::to_vec(&file).unwrap()).unwrap();
        let results = spec
            .env
            .iter()
            .find(|(name, _)| name == adapters::RESULTS_ENV);
        match results {
            Some((_, results)) => fs::write(results, &self.output).unwrap(),
            None => fs::write(dir.join("output.log"), &self.output).unwrap(),
        }
        if self.stopped {
            assert!(crate::steps::current().unwrap().stop_itself());
            return RunResult {
                exit: None,
                output: dir.join("output.log"),
                usage: Usage::default(),
                hung: false,
            };
        }
        // Not a panic, whose message would look like a failure in the test's output.
        std::panic::resume_unwind(Box::new("the container restarted"));
    }
}

fn runner_commands(world: &World) -> Vec<Vec<String>> {
    world.launcher.commands("runner")
}

#[test]
fn a_repeated_command_runs_only_the_checks_its_dead_run_had_not_passed() {
    let world = container();
    *world.launcher.listing.lock().unwrap() = ["a", "b", "c", "d"]
        .map(|check| format!("{{\"check\": \"unit:{check}\"}}\n"))
        .concat();
    let names = ["unit:a", "unit:b", "unit:c", "unit:d"];
    // `c` failed once, and the command may have been in the middle of `d`'s steps.
    die_running(
        &world,
        &names,
        "{\"check\":\"unit:a\",\"outcome\":\"pass\"}\n\
         {\"check\":\"unit:b\",\"outcome\":\"pass\"}\n\
         {\"check\":\"unit:c\",\"outcome\":\"fail\"}\n\
         {\"check\":\"unit:d\",\"outcome\":\"pass\"}\n",
    );
    let outputs = world.dir.join("results");
    assert_eq!(passed_since(&outputs, Timestamp::EPOCH), 2);
    assert_eq!(
        passed_since(&outputs, Timestamp::EPOCH.plus_seconds(1.0)),
        0,
        "passes from before a command began are not its own"
    );

    let repeated = run(&world, &names);
    assert!(repeated.passed(), "{repeated:?}");
    assert_eq!(repeated.outcomes.len(), 4);
    assert_eq!(runner_commands(&world), [["runner", "unit:c", "unit:d"]]);
    assert_eq!(cached(&world, "unit:a"), Some(Outcome::Pass));

    // Its own command ended, so nothing of it is left to take over.
    let journals = fs::read_dir(outputs.join("batches")).unwrap().count();
    assert_eq!(journals, 1, "only the dead command's journal is kept");
}

#[test]
fn an_unkeyed_pass_is_not_taken_over() {
    let world = container();
    die_running(
        &world,
        &["unit:a", "unit:b"],
        "{\"check\":\"unit:a\",\"outcome\":\"pass\",\"unkeyed\":true}\n\
         {\"check\":\"unit:b\",\"outcome\":\"pass\"}\n\
         {\"check\":\"unit:c\",\"outcome\":\"pass\"}\n",
    );
    assert!(run(&world, &["unit:a", "unit:b"]).passed());
    assert_eq!(runner_commands(&world), [["runner", "unit:a"]]);
}

#[test]
fn a_pass_on_other_inputs_is_not_taken_over() {
    let world = container();
    die_running(
        &world,
        &["unit:a", "unit:b"],
        "{\"check\":\"unit:a\",\"outcome\":\"pass\"}\n\
         {\"check\":\"unit:b\",\"outcome\":\"pass\"}\n",
    );
    world
        .git
        .set_object("src", Oid::new("e".repeat(40)).unwrap());
    assert!(run(&world, &["unit:a", "unit:b"]).passed());
    assert_eq!(runner_commands(&world), [["runner", "unit:a", "unit:b"]]);
}

#[test]
fn a_test_that_passed_before_the_restart_is_neither_built_nor_run_again() {
    let world = container();
    *world.launcher.nextest_run.lock().unwrap() =
        "{\"type\":\"test\",\"event\":\"failed\",\"name\":\"core::core$a\"}\n".to_owned();
    die_running(
        &world,
        &["rs:core::a"],
        "{\"type\":\"test\",\"event\":\"ok\",\"name\":\"core::core$a\"}\n\
         {\"type\":\"test\",\"event\":\"star",
    );
    assert_eq!(
        passed_since(&world.dir.join("results"), Timestamp::EPOCH),
        1
    );
    // Run again, it would fail.
    assert!(run(&world, &["rs:core::a"]).passed());
    assert_eq!(cached(&world, "rs:core::a"), Some(Outcome::Pass));
}

/// A landing's turn that reaches its limit stops the command that runs. The next pass runs only
/// the tests that the command had not passed.
#[test]
fn a_command_stopped_at_the_end_of_a_turn_keeps_its_passes_for_the_next_pass() {
    use crate::steps::{Kind, Work, global};

    let world = container();
    let activity = global().begin(Kind::Verb("land".to_owned()), Work::default());
    let _entered = activity.enter();
    let stopping = Context {
        launcher: Arc::new(DyingLauncher {
            script: world.launcher.clone(),
            runs: world.dir.join("runs"),
            output: "{\"check\":\"unit:a\",\"outcome\":\"pass\"}\n\
                     {\"check\":\"unit:b\",\"outcome\":\"pass\"}\n"
                .to_owned(),
            stopped: true,
        }),
        ..world.ctx.clone()
    };
    let names = ["unit:a", "unit:b"].map(name);
    let tree = TreeId::new("tree-01").unwrap();
    let cut = world.checks.run(&stopping, &tree, &names, &options(false));
    assert_eq!(cut.skipped, 2, "{cut:?}");
    assert!(activity.withdraw_own_stop());

    // The command may have been in the middle of `b`, which it named last.
    assert!(run(&world, &["unit:a", "unit:b"]).passed());
    assert_eq!(runner_commands(&world), [["runner", "unit:b"]]);
}

#[test]
fn a_fleet_machine_keeps_no_journal() {
    let world = jsonl_world();
    assert!(run(&world, &["unit:a"]).passed());
    assert!(!world.dir.join("results").join("batches").exists());
}
