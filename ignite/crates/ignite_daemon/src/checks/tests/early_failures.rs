//! A check that fails in a family that ends early is recorded on the verb's activity while the
//! other families still run, so its client can print it before the reply.

use std::sync::mpsc::channel;
use std::time::Duration;

use super::*;
use crate::steps::{Kind, Work};

fn family(name: &str) -> String {
    format!(
        "[family.{name}]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
         always = true\nneeds = []\nlist = \"lister\"\nrun = \"runner {{checks}}\"\n\
         inputs = [\"src\"]\n"
    )
}

#[test]
fn a_confirmed_failure_shows_on_the_activity_while_another_family_runs() {
    let manifest = [family("alpha"), family("beta")].concat();
    let world = world(&manifest, &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"alpha:a\"}\n{\"check\": \"beta:b\"}\n".to_owned();
    world
        .launcher
        .script("alpha:a", &[Some("fail"), Some("fail")]);
    let gate = Arc::new(Gate::default());
    *world.launcher.held.lock().unwrap() = Some(("beta:b".to_owned(), gate.clone()));

    let activity = crate::steps::global().begin(Kind::Verb("check".to_owned()), Work::default());
    let heard = activity.subscribe();
    let (done, finished) = channel();
    let runner = {
        let activity = activity.clone();
        let checks = world.checks.clone();
        let ctx = world.ctx.clone();
        std::thread::spawn(move || {
            let _entered = activity.enter();
            let options = RunOptions {
                verb: "check".to_owned(),
                ..options(false)
            };
            let gated = checks.gate(&ctx, &TreeId::new("tree-01").unwrap(), &options);
            let _ = done.send(gated);
        })
    };

    // The timeout only stops a hang: the line comes as soon as alpha's rerun fails.
    loop {
        let line = heard
            .recv_timeout(Duration::from_secs(120))
            .expect("the failure was never reported");
        if line == "failed alpha:a" {
            break;
        }
    }
    assert_eq!(activity.view().failed, ["alpha:a"]);
    assert!(
        finished.try_recv().is_err(),
        "the gate ended before beta ran"
    );

    gate.open();
    let gated = finished.recv().unwrap();
    runner.join().unwrap();
    assert_eq!(outcome(&gated.run, "alpha:a"), Outcome::Fail);
    assert_eq!(outcome(&gated.run, "beta:b"), Outcome::Pass);
    assert_eq!(activity.view().failed, ["alpha:a"]);
}

#[test]
fn an_unconfirmed_fault_never_streams_or_cancels_the_next_build() {
    let mut world = world(&family("alpha"), &["src/a.py"], FakeHistory::default());
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.gate.stream_fail_fast = true;
    world.git.set_tree_id(&world.dir, "tree-1");
    *world.launcher.listing.lock().unwrap() = r#"{"check":"alpha:a"}"#.into();
    world
        .launcher
        .script("alpha:a", &[Some("fail"), Some("pass")]);
    let activity = crate::steps::global().begin(Kind::Verb("check".into()), Work::default());
    let _entered = activity.enter();
    let options = RunOptions {
        verb: "check".into(),
        ..options(false)
    };
    let gated = world
        .checks
        .gate(&world.ctx, &TreeId::new("tree-01").unwrap(), &options);
    assert_eq!(outcome(&gated.run, "alpha:a"), Outcome::Flaky);
    assert!(activity.failed().is_empty());
    assert!(activity.gate_notices().is_empty());
}

#[test]
fn a_peer_is_cancelled_while_the_first_confirmation_is_already_visible() {
    use std::sync::{Barrier, atomic::AtomicBool};
    struct Blocking {
        script: Arc<ScriptLauncher>,
        together: Barrier,
        first: AtomicBool,
        release: Arc<Gate>,
    }
    impl Launcher for Blocking {
        fn run(&self, spec: &CommandSpec) -> RunResult {
            self.script.run(spec)
        }
        fn run_until(
            &self,
            spec: &CommandSpec,
            cancelled: &(dyn Fn() -> bool + Sync),
        ) -> RunResult {
            if spec.args.iter().any(|arg| arg == "alpha:a")
                && !self.first.swap(true, Ordering::SeqCst)
            {
                self.together.wait();
            }
            if spec.args.iter().any(|arg| arg == "beta:b") {
                self.together.wait();
                self.release.pass();
                assert!(cancelled(), "the other family was not cancelled");
                return RunResult {
                    output: self.script.dir.join("cancelled"),
                    exit: None,
                    usage: Usage::default(),
                    hung: false,
                };
            }
            self.script.run(spec)
        }
    }
    let manifest = [family("alpha"), family("beta")].concat();
    let mut world = world(&manifest, &["src/a.py"], FakeHistory::default());
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.gate.stream_fail_fast = true;
    *world.launcher.listing.lock().unwrap() =
        "{\"check\":\"alpha:a\"}\n{\"check\":\"beta:b\"}".into();
    world
        .launcher
        .script("alpha:a", &[Some("fail"), Some("fail")]);
    let release = Arc::new(Gate::default());
    world.ctx.launcher = Arc::new(Blocking {
        script: world.launcher.clone(),
        together: Barrier::new(2),
        first: AtomicBool::new(false),
        release: release.clone(),
    });
    let activity = crate::steps::global().begin(Kind::Verb("check".into()), Work::default());
    let heard = activity.subscribe();
    let (done, finished) = channel();
    let runner = std::thread::spawn(move || {
        let _entered = activity.enter();
        let options = RunOptions {
            verb: "check".into(),
            ..options(false)
        };
        let gated = world
            .checks
            .gate(&world.ctx, &TreeId::new("tree-01").unwrap(), &options);
        done.send(gated).unwrap();
    });
    loop {
        let line = heard.recv_timeout(Duration::from_secs(120)).unwrap();
        if line.starts_with("First confirmed failure · alpha:a · src/a.py:3") {
            break;
        }
    }
    assert!(finished.try_recv().is_err());
    release.open();
    let gated = finished.recv().unwrap();
    assert_eq!(outcome(&gated.run, "alpha:a"), Outcome::Fail);
    runner.join().unwrap();
}

/// Resolving the rebase changed the input key of the size check. The earlier pass cannot
/// cover the merged source, and the rule failure must be reported before the other work.
#[test]
fn a_resolved_conflict_is_checked_before_other_commands() {
    let manifest = [family("lint"), "early = true\n".into(), family("scan")].concat();
    let mut world = world(&manifest, &["src/a.py"], FakeHistory::default());
    world.ctx.config.land.recheck_on_overlap = vec![name("lint:size"), name("lint:ownership")];
    *world.launcher.listing.lock().unwrap() = r#"{"check":"lint:size"}
{"check":"lint:ownership"}
{"check":"lint:other"}
{"check":"scan:workspace"}"#
        .into();
    let options = RunOptions {
        verb: "land".into(),
        class: Class::Land,
        stage: ignite_core::protocol::hub::RunStage::Gate,
        ..options(false)
    };
    let tree = TreeId::new("tree-01").unwrap();
    let gated = world.checks.gate(&world.ctx, &tree, &options);
    assert!(gated.run.passed(), "{gated:?}");
    world.launcher.runs.lock().unwrap().clear();
    world
        .git
        .set_object("src", Oid::new("b".repeat(40)).unwrap());
    world
        .launcher
        .script("lint:size", &[Some("fail"), Some("fail")]);
    world
        .launcher
        .script("lint:ownership", &[Some("fail"), Some("fail")]);

    let merged = world.checks.gate(&world.ctx, &tree, &options);

    assert_eq!(outcome(&merged.run, "lint:size"), Outcome::Fail);
    assert_eq!(outcome(&merged.run, "lint:ownership"), Outcome::Fail);
    assert_eq!(merged.run.from_cache, 0, "{merged:?}");
    assert_eq!(world.launcher.commands("lister").len(), 1);
    let runs = world.launcher.commands("runner");
    assert_eq!(runs.len(), 2, "{runs:?}");
    assert!(
        runs.iter().all(|run| run.len() == 3
            && run[1..].contains(&"lint:size".to_owned())
            && run[1..].contains(&"lint:ownership".to_owned())),
        "{runs:?}"
    );
}
