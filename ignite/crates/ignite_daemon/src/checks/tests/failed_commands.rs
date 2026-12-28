//! The records of a landing's check commands and builds that fail.

use super::*;

fn tree() -> TreeId {
    TreeId::new("tree-01").unwrap()
}

fn landing() -> RunOptions {
    RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        ticket: Some("tk.7".parse().unwrap()),
        ..options(false)
    }
}

/// A jsonl family in the always set, so the gate runs every check it lists.
fn family(name: &str, needs: &str) -> String {
    format!(
        "[family.{name}]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
         always = true\nneeds = [{needs}]\nlist = \"lister\"\nrun = \"runner {{checks}}\"\n\
         inputs = [\"src\"]\n"
    )
}

const DEPS: &str =
    "[product.deps]\nbuild = \"make deps\"\ninputs = [\"src\"]\noutputs = [\"out\"]\n";

/// A runner of the one check `unit:a`, whose command fails, for a landing that runs its gate with
/// real checks: the runner, the launcher and hub it uses, and the directory of its trees.
pub(crate) fn failing_runner() -> (Arc<Checks>, Arc<dyn Launcher>, Arc<FakeHub>, PathBuf) {
    let world = world(&family("unit", ""), &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = "{\"check\": \"unit:a\"}\n".to_owned();
    world.launcher.script("unit:a", &[Some("fail"); 2]);
    *world.launcher.runner_exit.lock().unwrap() = 1;
    (world.checks, world.launcher, world.hub, world.dir)
}

/// Landings recorded 206,545 passing check commands in a week and no failing one. A command that
/// fails and a build that fails each leave a record with the outcome `fail`, and one that ended
/// because the landing was stopped leaves none.
#[test]
fn a_landings_failed_commands_and_builds_are_recorded_as_failed() {
    let failed = |world: &World| -> Vec<(String, String, f64)> {
        let records = world.hub.stored_records().into_iter();
        records
            .filter(|record| record.outcome == Some(Outcome::Fail))
            .map(|record| (record.verb, record.family.unwrap(), record.wall_s))
            .collect()
    };
    let lint = || {
        let world = world(&family("zlint", ""), &["src/a.py"], FakeHistory::default());
        *world.launcher.listing.lock().unwrap() = "{\"check\": \"zlint:a\"}\n".to_owned();
        world
            .launcher
            .script("zlint:a", &[Some("fail"), Some("fail")]);
        *world.launcher.runner_exit.lock().unwrap() = 1;
        world
    };
    let command = ("land".to_owned(), "zlint".to_owned(), 1.0);

    let refused = lint();
    let gated = refused.checks.gate(&refused.ctx, &tree(), &landing());
    assert!(!gated.run.passed());
    let recorded = failed(&refused);
    assert!(!recorded.is_empty());
    assert!(recorded.iter().all(|row| *row == command), "{recorded:?}");

    let stopped = lint();
    let steps = crate::steps::Steps::new(stopped.ctx.clock.clone());
    let activity = steps.begin(
        crate::steps::Kind::Verb("land".to_owned()),
        crate::steps::Work::default(),
    );
    let _entered = activity.enter();
    let asked = activity.clone();
    *stopped.launcher.on_run.lock().unwrap() = Some(Box::new(move || {
        let _ = asked.request_stop();
    }));
    let _ = stopped.checks.gate(&stopped.ctx, &tree(), &landing());
    assert!(!stopped.launcher.commands("runner").is_empty());
    assert_eq!(failed(&stopped), []);
}

#[test]
fn a_landings_failed_build_is_recorded_once_with_its_time() {
    let manifest = [DEPS.to_owned(), family("unit", "\"deps\"")].join("\n");
    let world = world(&manifest, &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = "{\"check\": \"unit:a\"}\n".to_owned();
    let broken = |wall_s| ignite_core::traits::BuildResult::Failed {
        output: world.dir.join("build.txt"),
        usage: Usage {
            wall_s,
            ..Usage::default()
        },
    };
    for wall_s in [40.0, 0.0] {
        world.builds.script(&tree(), "deps", broken(wall_s));
        let gated = world.checks.gate(&world.ctx, &tree(), &landing());
        assert!(!gated.run.passed());
    }

    let builds: Vec<_> = (world.hub.stored_records().into_iter())
        .filter(|record| record.verb == "build")
        .map(|record| (record.family.unwrap(), record.outcome, record.wall_s))
        .collect();
    assert_eq!(builds, [("deps".to_owned(), Some(Outcome::Fail), 40.0)]);
}
