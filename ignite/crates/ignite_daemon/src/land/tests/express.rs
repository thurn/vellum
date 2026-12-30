//! Express landings and the release branch moved over a hand-pushed commit.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use ignite_core::config::Express;
use ignite_core::ids::{Commit, TreeId};
use ignite_core::protocol::client::Exit;

use super::{World, world_with_checks};
use crate::land::Landing;
use crate::land::env::GateTree;
use crate::land::express::{ExpressLane, ExpressRun};
use crate::land::records::Records;

/// Runs while an express run goes, once each, in order: another machine landing.
type Hook = Box<dyn FnOnce() + Send>;

/// An express lane that records the commits it ran on and fails when told to.
#[derive(Default)]
pub(super) struct FakeExpress {
    pub(super) ran: Mutex<Vec<Commit>>,
    /// The trees `run_in` ran in.
    pub(super) trees: Mutex<Vec<PathBuf>>,
    /// The express commands each `run_in` was given.
    commands: Mutex<Vec<Vec<String>>>,
    fails: bool,
    /// The end of the failed command's output, when the test says one.
    output: Option<&'static str>,
    hooks: Mutex<VecDeque<Hook>>,
}

impl ExpressLane for FakeExpress {
    fn tree(&self) -> GateTree {
        GateTree {
            tree: TreeId::new("express").unwrap(),
            path: PathBuf::from("/ignite-test-trees/express"),
        }
    }

    fn run(&self, commit: &Commit) -> ExpressRun {
        self.ran.lock().unwrap().push(commit.clone());
        ExpressRun {
            ran: vec![("cargo test".to_owned(), 12.0)],
            failure: self.fails.then(|| {
                let output = self.output.unwrap_or("test x ... FAILED");
                ("cargo test".to_owned(), output.to_owned())
            }),
            cores: 3,
            ..ExpressRun::default()
        }
    }

    fn run_in(&self, tree: &std::path::Path, express: &Express, _changed: &[String]) -> ExpressRun {
        self.trees.lock().unwrap().push(tree.to_path_buf());
        self.commands.lock().unwrap().push(express.commands.clone());
        let hook = self.hooks.lock().unwrap().pop_front();
        if let Some(hook) = hook {
            hook();
        }
        self.run(&Commit::new("0".repeat(40)).unwrap())
    }
}

/// A world with a release branch, the express commands configured for `ignite/**`, and the
/// express lane `lane` on the machine.
pub(super) fn express_world(lane: &Arc<FakeExpress>) -> World {
    let mut world = world_with_checks(vec![
        ("unit:a", vec!["a.txt"]),
        ("rel:smoke", vec!["ignite/lib.rs"]),
        ("unit:suite::both", vec!["ignite/both.rs"]),
    ]);
    let config = &mut world.ctx.config;
    config.repository.release = Some("release".to_owned());
    config.repository.release_family = Some("rel".to_owned());
    config.express = Some(Express {
        paths: vec!["ignite/**".to_owned()],
        tree: PathBuf::from("trees/express"),
        dir: "ignite".to_owned(),
        commands: vec!["cargo test".to_owned()],
        non_build_commands: Vec::new(),
        formatting: Vec::new(),
        families: Vec::new(),
        inert: Vec::new(),
    });
    let pause_clock = world.clock.clone();
    world.landing = Arc::new(Landing {
        trees: world.trees.clone(),
        gate: world.gate.clone(),
        records: Records::new(&world.records),
        express: Some(lane.clone()),
        format: None,
        pause: Arc::new(move |seconds| pause_clock.advance(seconds)),
        emergency_db: None,
    });
    world
}

fn released(world: &World) -> Vec<String> {
    let repo = world.git.repo.lock().unwrap();
    repo.branch_pushes
        .iter()
        .map(|(branch, _)| branch.clone())
        .chain(repo.replaces.iter().map(|(branch, ..)| branch.clone()))
        .collect()
}

#[test]
fn a_landing_that_changes_only_ignite_runs_the_express_commands_instead_of_the_gate() {
    let command = "uv run python select_targets.py -- cargo nextest run --workspace";
    for file in [
        "ignite/crates/ignite_cli/src/main.rs",
        "ignite/crates/ignite_daemon/src/land.rs",
    ] {
        let lane = Arc::new(FakeExpress::default());
        let mut world = express_world(&lane);
        world.ctx.config.express.as_mut().unwrap().commands = vec![command.to_owned()];
        world.hold("tree-01", "t.1", "local_a", &[(file, "new")]);

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert!(
            reply
                .text
                .contains("express  1 commands passed in 12 s on 3 cores"),
            "{}",
            reply.text
        );
        assert!(!reply.text.contains("gate     "), "{}", reply.text);
        assert_eq!(*lane.commands.lock().unwrap(), [[command]]);
        let pushes = world.git.pushes();
        assert_eq!(pushes.len(), 1);
        // The commands ran in the ticket tree, at the rebased commit, and it pushed from there.
        assert_eq!(*lane.trees.lock().unwrap(), [pushes[0].0.clone()]);
        assert!(pushes[0].0.ends_with("tree-01"), "{:?}", pushes[0].0);
        assert!(world.gate.passes.lock().unwrap().is_empty());
        // The express commands stand in for the release family, which is not run again.
        assert!(world.gate.family_runs.lock().unwrap().is_empty());
        assert_eq!(released(&world), ["release"]);
        assert_eq!(world.landings().len(), 1);
        // No landing tree was taken.
        assert_eq!(world.trees.landing.lock().unwrap().len(), 1);
    }
}

#[test]
fn a_landing_that_also_changes_other_files_goes_through_the_gate() {
    let lane = Arc::new(FakeExpress::default());
    let world = express_world(&lane);
    world.hold(
        "tree-01",
        "t.1",
        "local_a",
        &[("ignite/lib.rs", "new"), ("a.txt", "mine")],
    );

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(lane.ran.lock().unwrap().is_empty());
    assert_eq!(world.gate.passes.lock().unwrap().len(), 1);
    assert!(!reply.text.contains("express  "), "{}", reply.text);
}

#[test]
fn express_keeps_release_units_and_leaves_integration_fixtures_to_the_tip_sweep() {
    use ignite_core::config::Config;
    use ignite_core::manifest::{Family, Stage};
    use ignite_core::test_files::read_to_string;
    use ignite_core::tipround::shared::train::VERDICT_BOUND_HOURS;

    let config = Config::parse("ignite.toml", &read_to_string("ignite.toml").unwrap()).unwrap();
    let express = config.express.as_ref().unwrap();
    let command = express
        .commands
        .iter()
        .find(|command| crate::steps::uncovered::nextest_run(command))
        .unwrap();
    let args: Vec<_> = command.split_whitespace().collect();
    assert!(
        args.windows(4)
            .any(|words| words == ["--", "cargo", "nextest", "run"])
    );
    assert!(args.contains(&"--workspace"));
    assert!(args.windows(2).any(|pair| pair == ["--profile", "express"]));

    let checks = config.repository.checks.join("rest.toml");
    let manifest: toml::Value = toml::from_str(&read_to_string(checks).unwrap()).unwrap();
    let gate: Family = manifest["family"][config.repository.release_family.as_deref().unwrap()]
        .clone()
        .try_into()
        .unwrap();
    let tip: Family = manifest["family"]["ignite-integration"]
        .clone()
        .try_into()
        .unwrap();
    let (tip_list, deferred) = tip.list.as_deref().unwrap().split_once(" -E ").unwrap();
    let (gate_list, gate_filter) = gate.list.as_deref().unwrap().split_once(" -E ").unwrap();
    assert_eq!(gate.stage, Stage::Gate);
    assert_eq!(tip.stage, Stage::Candidate);
    assert_eq!(gate_filter, format!("!({deferred})"));
    let flags = |command: &str| {
        command
            .split_once(" --locked ")
            .unwrap()
            .1
            .replace(" --tests ", " ")
    };
    assert_eq!(flags(gate_list), flags(tip_list));
    assert_eq!(tip.platforms, gate.platforms);
    assert_eq!(tip.defer_platforms, gate.defer_platforms);
    assert_eq!(
        flags(gate.run.as_deref().unwrap()),
        flags(tip.run.as_deref().unwrap())
    );
    for &os in tip.platforms.tip_platforms().unwrap() {
        assert!(config.runs_family(Some(os), "ignite-integration"));
    }
    let train = config.effective_train().unwrap();
    assert!(train.sweep_deferred);
    assert!(f64::from(train.interval_hours) < VERDICT_BOUND_HOURS);

    let nextest_path = PathBuf::from(&express.dir).join(".config/nextest.toml");
    let nextest: toml::Value = toml::from_str(&read_to_string(nextest_path).unwrap()).unwrap();
    let filter = nextest["profile"]["express"]["default-filter"]
        .as_str()
        .unwrap();
    let compact: String = filter.split_whitespace().collect();
    // The only extra exclusions are the two tests already deferred by express before the
    // integration split. The rest of the gate's unit tests run in express, where a failure
    // prevents a release push (see the test below).
    assert_eq!(
        compact,
        format!(
            "not(({deferred})|(binary_id(=ignite_daemon)&(\
             test(=update::install::tests::the_process_handoff_runs_install_in_the_stored_build)|\
             test(=idle::tests::about_one_hit_in_two_hundred_is_sampled_and_audited_in_idle_time))))"
        )
    );
}

#[test]
fn a_failing_express_command_lands_nothing_and_shows_its_output() {
    let lane = Arc::new(FakeExpress {
        fails: true,
        ..FakeExpress::default()
    });
    let world = express_world(&lane);
    world.hold("tree-01", "t.1", "local_a", &[("ignite/lib.rs", "new")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(reply.text.contains("`cargo test` failed"), "{}", reply.text);
    assert!(reply.text.contains("test x ... FAILED"), "{}", reply.text);
    assert!(
        reply.text.contains("rerun    cd ignite && cargo test"),
        "{}",
        reply.text
    );
    assert!(world.git.pushes().is_empty());
    assert!(world.landings().is_empty());
    assert_eq!(world.hub.holder("staging"), None);
    assert!(released(&world).is_empty());
}

/// What cargo-nextest prints last when `suite both` failed.
const BOTH_FAILED: &str = "     Summary [   9.1s] 7 tests run: 6 passed, 1 failed\n        \
     FAIL [   0.093s] ( 5/17) suite both\nerror: test run failed";

/// A world whose express run fails the test `suite both`, which reads `ignite/both.rs` and fails
/// wherever that file says `broken`.
fn world_failing_both() -> World {
    failing_lane().0
}

fn failing_lane() -> (World, Arc<FakeExpress>) {
    let lane = Arc::new(FakeExpress {
        fails: true,
        output: Some(BOTH_FAILED),
        ..FakeExpress::default()
    });
    let mut world = express_world(&lane);
    let express = world.ctx.config.express.as_mut().unwrap();
    express.families = vec!["unit".to_owned()];
    world
        .gate
        .broken_by
        .lock()
        .unwrap()
        .push(("unit:suite::both", "ignite/both.rs", "broken"));
    (world, lane)
}

#[test]
fn an_express_test_that_fails_at_the_tip_too_is_said_to_and_its_regression_is_filed() {
    let world = world_failing_both();
    world.git.land_other(&[("ignite/both.rs", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("ignite/lib.rs", "new")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    let text = &reply.text;
    assert!(
        text.contains("tip      unit:suite::both fails on staging"),
        "{text}"
    );
    assert!(text.contains("without this change too (tk.1)"), "{text}");
    assert!(text.contains("ignite release --hold-until tk.1"), "{text}");
    assert!(!text.contains("fix it in your tree"), "{text}");
    assert_eq!(world.hub.hub.regressions().len(), 1);
    assert!(world.git.pushes().is_empty());
}

#[test]
fn an_express_test_that_passes_at_the_tip_is_the_changes_to_fix() {
    let world = world_failing_both();
    world.hold("tree-01", "t.1", "local_a", &[("ignite/lib.rs", "new")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    let text = &reply.text;
    assert!(
        text.contains("tip      unit:suite::both passes on staging"),
        "{text}"
    );
    assert!(text.contains("next     fix it in your tree"), "{text}");
    assert!(world.hub.hub.regressions().is_empty());
}

/// The release branch holds a commit pushed there by hand, which the landing rebased: the
/// fast-forward push is refused, and the landing moves the branch over that commit because it
/// holds its changes.
#[test]
fn the_release_branch_is_moved_over_a_hand_pushed_copy_of_the_landed_change() {
    let lane = Arc::new(FakeExpress::default());
    let world = express_world(&lane);
    let by_hand = Commit::new("e".repeat(40)).unwrap();
    world
        .git
        .repo
        .lock()
        .unwrap()
        .other_tips
        .insert("release".to_owned(), by_hand.clone());
    world
        .git
        .other_branch_rejected
        .store(true, Ordering::SeqCst);
    world.git.copies_hold.store(true, Ordering::SeqCst);
    world.hold("tree-01", "t.1", "local_a", &[("ignite/lib.rs", "new")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let landed = world.git.pushes()[0].1.clone();
    assert_eq!(
        world.git.repo.lock().unwrap().replaces,
        [("release".to_owned(), landed.clone(), by_hand)]
    );
    assert!(
        reply
            .text
            .contains(&format!("next     ignite wait deploy-{landed}")),
        "{}",
        reply.text
    );
}

#[test]
fn the_release_branch_is_not_moved_over_a_commit_whose_changes_the_landing_lacks() {
    let lane = Arc::new(FakeExpress::default());
    let world = express_world(&lane);
    let foreign = Commit::new("e".repeat(40)).unwrap();
    world
        .git
        .repo
        .lock()
        .unwrap()
        .other_tips
        .insert("release".to_owned(), foreign);
    world
        .git
        .other_branch_rejected
        .store(true, Ordering::SeqCst);
    world.hold("tree-01", "t.1", "local_a", &[("ignite/lib.rs", "new")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply
            .text
            .contains("release not moved: it holds eeeeeee, whose changes to ignite/"),
        "{}",
        reply.text
    );
    assert!(world.git.repo.lock().unwrap().replaces.is_empty());
}

/// While the landing's first express run goes, another machine lands `changes`.
fn lands_during_first_run(
    world: &Arc<World>,
    lane: &FakeExpress,
    changes: &'static [(&'static str, &'static str)],
) {
    let other = world.clone();
    lane.hooks
        .lock()
        .unwrap()
        .push_back(Box::new(move || other.git.land_other(changes)));
}

#[test]
fn an_express_pass_that_lost_the_race_to_unrelated_files_pushes_without_running_again() {
    let lane = Arc::new(FakeExpress::default());
    let world = Arc::new(express_world(&lane));
    world.hold("tree-01", "t.1", "local_a", &[("ignite/lib.rs", "new")]);
    lands_during_first_run(&world, &lane, &[("ignite/other.rs", "theirs")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    assert_eq!(lane.trees.lock().unwrap().len(), 1);
    assert!(
        reply.text.contains("cores, on an earlier pass"),
        "{}",
        reply.text
    );
    let pushes = world.git.pushes();
    assert_eq!(pushes.len(), 1);
    let history = world.git.repo.lock().unwrap().history.clone();
    assert_eq!(world.git.parent_of(&pushes[0].1), Some(history[1].clone()));
    assert_eq!(released(&world), ["release"]);
}

#[test]
fn a_second_express_pass_reuses_the_run_when_the_tip_already_has_its_documentation() {
    let lane = Arc::new(FakeExpress::default());
    let mut world = express_world(&lane);
    world.ctx.config.express.as_mut().unwrap().inert = vec!["ignite/notes.md".to_owned()];
    let world = Arc::new(world);
    world.hold(
        "tree-01",
        "t.1",
        "local_a",
        &[("ignite/lib.rs", "new"), ("ignite/notes.md", "the notes")],
    );
    lands_during_first_run(
        &world,
        &lane,
        &[
            ("ignite/notes.md", "the notes"),
            ("other.txt", "their work"),
        ],
    );

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    assert!(reply.text.contains("on an earlier pass"), "{}", reply.text);
    assert_eq!(lane.trees.lock().unwrap().len(), 1);
    assert_eq!(released(&world), ["release"]);
}

#[test]
fn an_express_pass_that_lost_the_race_to_a_lock_file_change_runs_the_commands_again() {
    let lane = Arc::new(FakeExpress::default());
    let world = Arc::new(express_world(&lane));
    world.hold("tree-01", "t.1", "local_a", &[("ignite/lib.rs", "new")]);
    lands_during_first_run(&world, &lane, &[("ignite/Cargo.lock", "bumped")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    assert_eq!(lane.trees.lock().unwrap().len(), 2);
    assert!(!reply.text.contains("earlier pass"), "{}", reply.text);
}

#[test]
fn build_inputs_are_manifests_in_the_workspace_and_toolchain_files_anywhere() {
    use crate::land::express::is_build_input;
    assert!(is_build_input("ignite/Cargo.lock", "ignite"));
    assert!(is_build_input("ignite/crates/x/Cargo.toml", "ignite"));
    assert!(is_build_input("rust-toolchain.toml", "ignite"));
    assert!(is_build_input(".cargo/config.toml", "ignite"));
    assert!(!is_build_input("rust/Cargo.lock", "ignite"));
    assert!(!is_build_input("ignite/crates/x/src/lib.rs", "ignite"));
}

#[test]
fn a_failed_clippy_names_clippy_on_the_failing_crate_as_the_rerun() {
    use crate::land::express::rerun_command;
    let clippy = "cargo clippy --locked --all-targets -- -D warnings";
    let named = "error: this function has too many lines (130/100)\n  \
                 --> crates/ignite_daemon/src/land.rs:350:5\n\
                 error: could not compile `ignite_daemon` (lib test) due to 1 previous error";
    assert_eq!(
        rerun_command(clippy, named),
        "cargo clippy -p ignite_daemon --all-targets -- -D warnings"
    );
    let path_only = "error: unused import\n   --> crates/ignite_core/src/lib.rs:3:5";
    assert_eq!(
        rerun_command(clippy, path_only),
        "cargo clippy -p ignite_core --all-targets -- -D warnings"
    );
    assert_eq!(
        rerun_command(clippy, "no diagnostics"),
        "cargo clippy --all-targets -- -D warnings"
    );
    assert_eq!(rerun_command("cargo test", named), "cargo test");
}

/// Two independent candidates fail the same test. Only the base comparison
/// can be shared, and only while the evidence still applies.
fn two_candidates() -> (World, Arc<FakeExpress>) {
    let (world, lane) = failing_lane();
    *world.hub.comparison_db.lock().unwrap() = Some(ignite_store::hub::open_in_memory().unwrap());
    world.git.land_other(&[("ignite/both.rs", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("ignite/a.rs", "mine")]);
    world.hold("tree-02", "t.2", "local_b", &[("ignite/b.rs", "yours")]);
    (world, lane)
}

#[test]
fn two_express_candidates_share_only_the_confirmed_base_failure() {
    let (world, lane) = two_candidates();
    *world.gate.diagnostic.lock().unwrap() = Some("x".repeat(1024 * 1024));
    let first = world.land_as("tree-01", "local_a");
    assert_eq!(first.exit, Exit::CheckFailed, "{}", first.text);
    let second = world.land_as("tree-02", "local_b");
    assert_eq!(second.exit, Exit::CheckFailed, "{}", second.text);
    assert!(
        second.text.contains("ignite release --hold-until"),
        "{}",
        second.text
    );
    assert_eq!(lane.ran.lock().unwrap().len(), 2);
    assert_eq!(world.gate.checks_runs.lock().unwrap().len(), 1);
    assert!(world.git.pushes().is_empty());
}

#[test]
fn express_rechecks_a_repair_changed_settings_and_expired_evidence() {
    for change in ["repair", "settings", "expired", "edited"] {
        let (mut world, lane) = two_candidates();
        let first = world.land_as("tree-01", "local_a");
        assert_eq!(first.exit, Exit::CheckFailed, "{}", first.text);
        match change {
            "repair" => world.git.land_other(&[("ignite/both.rs", "fixed")]),
            "settings" => world
                .ctx
                .config
                .express
                .as_mut()
                .unwrap()
                .commands
                .push("more".into()),
            "expired" => world.clock.advance(86401.0),
            _ => {
                world.gate.edited.lock().unwrap().push("unit:suite::both");
            }
        }
        let second = world.land_as("tree-02", "local_b");
        assert_eq!(second.exit, Exit::CheckFailed, "{change}: {}", second.text);
        if change == "repair" {
            assert!(second.text.contains("passes on staging"), "{}", second.text);
            assert!(!second.text.contains("--hold-until"));
        }
        assert_eq!(lane.ran.lock().unwrap().len(), 2);
        assert_eq!(
            world.gate.checks_runs.lock().unwrap().len(),
            2,
            "{change}: {}",
            second.text
        );
        assert!(world.git.pushes().is_empty());
    }
}

#[test]
fn only_an_open_regression_can_hold_the_next_express_candidate() {
    for status in ["open", "closed"] {
        let (world, _) = two_candidates();
        let first = world.land_as("tree-01", "local_a");
        assert_eq!(first.exit, Exit::CheckFailed, "{}", first.text);
        {
            let db = world.hub.comparison_db.lock().unwrap();
            let conn = db.as_ref().unwrap();
            conn.execute_batch(&format!(
            "INSERT INTO tickets (id, title, status, created_at, created_by, updated_at, version)
             VALUES ('Trepair', 'Regression', '{status}', 'x', 't', 'x', 0);
             INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
             SELECT check_name, 'Trepair', commit_sha, commit_sha, 'open' FROM staging_comparisons;"
        ))
            .unwrap();
        }
        let second = world.land_as("tree-02", "local_b");
        assert_eq!(second.exit, Exit::CheckFailed, "{}", second.text);
        assert_eq!(
            second.text.contains("--hold-until Trepair"),
            status == "open",
            "{}",
            second.text
        );
        assert_eq!(
            world.gate.checks_runs.lock().unwrap().len(),
            if status == "open" { 1 } else { 2 }
        );
    }
}
