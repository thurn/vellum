//! The landing gate stops at the first fault it knows of: an invalid manifest entry refuses the
//! landing before any family that needs a product is listed, and a confirmed failure starts no
//! further command in any family.

use ignite_core::protocol::hub::RunStage;
use std::sync::atomic::AtomicBool;

use ignite_core::protocol::hub::CachedResult;

use super::*;

fn tree() -> TreeId {
    TreeId::new("tree-01").unwrap()
}

fn landing() -> RunOptions {
    RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        rerun: false,
        ticket: Some("tk.7".parse().unwrap()),
        session: None,
        reserve: None,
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

/// A landing was refused for three invalid manifest entries only after it built every product
/// and ran 5,478 checks, though the entries were known to be invalid once listed. The families
/// that list without building now go first, while the products the other families need to be
/// listed build, and an invalid entry among them refuses the landing before any other family
/// is listed or any check runs.
#[test]
fn an_invalid_entry_refuses_the_landing_before_anything_runs() {
    let manifest = [
        DEPS.to_owned(),
        family("unit", "\"deps\""),
        family("zlint", ""),
    ]
    .join("\n");
    let world = world(&manifest, &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = "{\"check\": \"unit:a\"}\n\
         {\"check\": \"zlint:ok\"}\n\
         {\"check\": \"zlint:bad\", \"inputs\": [\"docs/*.json\"]}\n"
        .to_owned();

    let gated = world.checks.gate(&world.ctx, &tree(), &landing());

    assert!(!gated.run.passed());
    // `zlint` ran in the fast pre-pass before `unit` was listed or `deps` was built.
    assert!(world.builds.requests().is_empty(), "nothing built");
    assert!(world.launcher.commands("runner").is_empty(), "nothing ran");
    assert_eq!(world.launcher.commands("lister").len(), 1, "only zlint");
    assert_eq!(gated.run.unlisted, ["unit"]);
    let bad = &gated.run.failures[0];
    assert_eq!(bad.check, name("zlint:bad"));
    assert_eq!(bad.reason, Some(IncompleteReason::InvalidEntry));
    let text = verbs::render(&verbs::gate_lines(&gated));
    assert!(text.contains("INCOMPLETE zlint:bad"), "{text}");
    assert!(
        text.contains("stopped  at the first fault: 1 family not listed"),
        "{text}"
    );
}

/// A failing check in a fast no-build always family stops the gate before any compiled or unbuilt
/// product is built or any heavier family is listed.
#[test]
fn a_failing_no_build_check_refuses_the_gate_before_any_build_starts() {
    let manifest = [
        DEPS.to_owned(),
        family("unit", "\"deps\""),
        family("zlint", ""),
    ]
    .join("\n");
    let world = world(&manifest, &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"unit:a\"}\n{\"check\": \"zlint:cap\"}\n".to_owned();
    world
        .launcher
        .script("zlint:cap", &[Some("fail"), Some("fail")]);

    let gated = world.checks.gate(&world.ctx, &tree(), &landing());

    assert!(!gated.run.passed());
    assert!(
        world.builds.requests().is_empty(),
        "deps must not build when zlint fails: {:?}",
        world.builds.requests()
    );
    assert_eq!(world.launcher.commands("lister").len(), 1, "only zlint");
    assert_eq!(gated.run.unlisted, ["unit"]);
    assert_eq!(gated.run.outcomes, [(name("zlint:cap"), Outcome::Fail)]);
}

/// A change broke two families of the fast pre-pass, which build nothing. The pre-pass stopped
/// at the first confirmed failure, so the refusal named one of them, and the agent found the
/// other only on its next `ignite land`. Here `zrule` needs a product that is current and that
/// the change does not touch, so it is in the pre-pass but waits until the families that need
/// nothing have run, and the stop at `zlint`'s failure skipped it. Every pre-pass family now
/// runs to its end, so one refusal names both, and still nothing builds and no heavier family
/// is listed.
#[test]
fn one_refusal_names_every_failing_family_of_the_fast_pre_pass() {
    const ENV: &str =
        "[product.env]\nbuild = \"make env\"\ninputs = [\"data\"]\noutputs = [\"env\"]\n";
    for stream in [false, true] {
        let manifest = [
            DEPS.to_owned(),
            ENV.to_owned(),
            family("unit", "\"deps\""),
            family("zlint", ""),
            family("zrule", "\"env\""),
        ]
        .join("\n");
        let mut world = world(&manifest, &["src/a.py"], FakeHistory::default());
        world.ctx.config.gate.zero_extra_builds = stream;
        world.ctx.config.gate.stream_fail_fast = stream;
        world
            .git
            .set_object("data", Oid::new("d".repeat(40)).unwrap());
        *world.launcher.listing.lock().unwrap() = "{\"check\": \"unit:a\"}\n\
             {\"check\": \"zlint:cap\"}\n{\"check\": \"zrule:words\"}\n"
            .to_owned();
        for check in ["zlint:cap", "zrule:words"] {
            world.launcher.script(check, &[Some("fail"), Some("fail")]);
        }

        let gated = world.checks.gate(&world.ctx, &tree(), &landing());

        let mut failed: Vec<&str> = gated
            .run
            .failures
            .iter()
            .filter(|f| f.outcome == Outcome::Fail)
            .map(|f| f.check.as_str())
            .collect();
        failed.sort_unstable();
        assert_eq!(
            failed,
            ["zlint:cap", "zrule:words"],
            "stream {stream}: {gated:?}"
        );
        assert_eq!(gated.run.skipped, 0, "stream {stream}: {gated:?}");
        let built = world.builds.requests();
        assert!(
            !built.iter().any(|b| format!("{b:?}").contains("deps")),
            "stream {stream}: {built:?}"
        );
        assert_eq!(gated.run.unlisted, ["unit"], "stream {stream}");
    }
}

/// A check reports failures in both a fast family and a family that needs a build.
#[test]
fn check_reports_failures_across_fast_and_built_families() {
    let manifest = [
        DEPS.to_owned(),
        family("unit", "\"deps\""),
        family("zlint", ""),
    ]
    .join("\n");
    let world = world(&manifest, &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"unit:a\"}\n{\"check\": \"zlint:b\"}\n".to_owned();
    world
        .launcher
        .script("unit:a", &[Some("fail"), Some("fail")]);
    world
        .launcher
        .script("zlint:b", &[Some("fail"), Some("fail")]);
    let mut options = landing();
    options.verb = "check".to_owned();

    let gated = world.checks.gate(&world.ctx, &tree(), &options);

    assert_eq!(gated.run.failures.len(), 2, "{gated:?}");
    assert!(gated.run.failures.iter().any(|f| f.check == name("unit:a")));
    assert!(
        gated
            .run
            .failures
            .iter()
            .any(|f| f.check == name("zlint:b"))
    );
    assert_eq!(gated.run.skipped, 0);
    assert!(gated.run.unlisted.is_empty());
    let text = verbs::render(&verbs::gate_lines(&gated));
    assert!(!text.contains("stopped  "), "{text}");
}

/// The overlap check passes on the landing tree before the rest. It runs once, and every
/// required check still gets a verdict.
#[test]
fn passing_no_build_checks_run_once_before_heavy_families() {
    let manifest = [
        DEPS.to_owned(),
        family("unit", "\"deps\""),
        family("zlint", ""),
    ]
    .join("\n");
    let mut world = world(&manifest, &["src/a.py"], FakeHistory::default());
    world.ctx.config.land.recheck_on_overlap = vec![name("zlint:size")];
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"unit:a\"}\n{\"check\": \"zlint:other\"}\n{\"check\": \"zlint:size\"}\n"
            .to_owned();

    let gated = world.checks.gate(&world.ctx, &tree(), &landing());

    assert!(gated.run.passed(), "{gated:?}");
    assert!(!world.builds.requests().is_empty(), "deps built for unit");
    assert_eq!(
        world.launcher.commands("runner"),
        [
            ["runner", "zlint:size"],
            ["runner", "zlint:other"],
            ["runner", "unit:a"],
        ]
    );
    assert_eq!(gated.run.outcomes.len(), 3, "{:?}", gated.run.outcomes);
    assert_eq!(gated.run.ran, 3);
}

/// `ignite check` prints a copy-pasteable `rerun` line covering every shown failing check and
/// tells the caller to pass `ignite test` on them before running `ignite check` again.
#[test]
fn check_failure_names_all_failing_checks_in_rerun_and_next() {
    let manifest = family("zlint", "");
    let world = world(&manifest, &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"zlint:a\"}\n{\"check\": \"zlint:b\"}\n".to_owned();
    world
        .launcher
        .script("zlint:a", &[Some("fail"), Some("fail")]);
    world
        .launcher
        .script("zlint:b", &[Some("fail"), Some("fail")]);

    let verb = verbs::CheckVerb {
        checks: Arc::clone(&world.checks),
        express: None,
    };
    let req = ignite_core::protocol::client::Request {
        verb: "check".to_owned(),
        args: Vec::new(),
        cwd: world.dir.join("trees/tree-01"),
        session: None,
        wait_s: 30,
        pid: None,
    };
    let reply = crate::server::Verb::run(&verb, &world.ctx, &req);

    assert_eq!(reply.exit, ignite_core::protocol::client::Exit::CheckFailed);
    assert!(
        reply.text.contains("rerun    ignite test zlint:a zlint:b"),
        "{}",
        reply.text
    );
    assert!(
        reply
            .text
            .contains("pass `ignite test` on them (plus clippy for any edited crate)"),
        "{}",
        reply.text
    );
}

#[test]
fn confirmed_gate_failures_in_a_clean_ticket_tree_refer_to_landing() {
    let manifest = family("zlint", "");
    let world = world(&manifest, &["src/a.py"], FakeHistory::default());
    let git = |args: &[&str]| {
        let result = std::process::Command::new("git")
            .args(args)
            .current_dir(&world.dir)
            .output()
            .unwrap();
        assert!(result.status.success(), "{:?}", result.stderr);
    };
    git(&["init", "-q"]);
    // The fake launcher writes logs in this checkout. Only the draft represents work.
    fs::write(world.dir.join(".git/info/exclude"), "/*\n!/draft\n").unwrap();
    git(&[
        "-c",
        "user.name=Test",
        "-c",
        "user.email=test@example.com",
        "commit",
        "--allow-empty",
        "-qm",
        "base",
    ]);

    let steps = crate::steps::Steps::new(world.ctx.clock.clone());
    let activity = steps.begin(
        crate::steps::Kind::Verb("check".to_owned()),
        crate::steps::Work {
            ticket: Some("tk.7".parse().unwrap()),
            ..crate::steps::Work::default()
        },
    );
    let _entered = activity.enter();
    let verb = verbs::CheckVerb {
        checks: Arc::clone(&world.checks),
        express: None,
    };
    let req = Request {
        verb: "check".to_owned(),
        args: vec!["--rerun".to_owned()],
        cwd: world.dir.clone(),
        session: None,
        wait_s: 30,
        pid: None,
    };
    *world.launcher.listing.lock().unwrap() = "{\"check\": \"zlint:a\"}\n".to_owned();
    for dirty in [false, true] {
        if dirty {
            fs::write(world.dir.join("draft"), "uncommitted").unwrap();
        }
        world
            .launcher
            .script("zlint:a", &[Some("fail"), Some("fail")]);
        let reply = verb.run(&world.ctx, &req);
        assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
        assert_eq!(
            reply.text.contains("next     run `ignite land`"),
            !dirty,
            "{}",
            reply.text
        );
        assert!(world.hub.stored_verdicts().is_empty());
    }
}

/// The history of a family in which each check costs `cost` billion instructions.
fn history(family: &str, checks: &[&str], cost: f64) -> CheckStatsReply {
    CheckStatsReply {
        startup_billions: None,
        startup_cpu_s: None,
        family: family.to_owned(),
        family_rate: 0.1,
        runs: None,
        checks: checks
            .iter()
            .map(|check| CheckStats {
                last_result: None,
                check: name(check),
                family: family.into(),
                state: CheckState::On,
                areas: Vec::new(),
                median_cost: Some(cost),
                unit: "instructions".into(),
            })
            .collect(),
    }
}

/// The gate ran its families in name order and finished every one after a check had failed.
/// It now starts every family at once, and once a failure is confirmed by its rerun starts no
/// further command. Whether the long family's one command started before the failure was
/// confirmed depends on how the threads interleave, so either answer is accepted; the
/// deterministic tests of the stop flag are below.
#[test]
fn a_confirmed_failure_in_a_cheap_family_refuses_the_landing() {
    let manifest = [family("along", ""), family("cheap", "")].join("\n");
    let mut replies = FakeHistory::default();
    let long = ["along:a", "along:b", "along:c"];
    replies
        .replies
        .insert("along".to_owned(), history("along", &long, 100.0));
    replies
        .replies
        .insert("cheap".to_owned(), history("cheap", &["cheap:x"], 1.0));
    let world = world(&manifest, &["src/a.py"], replies);
    *world.launcher.listing.lock().unwrap() = "{\"check\": \"along:a\"}\n\
         {\"check\": \"along:b\"}\n{\"check\": \"along:c\"}\n{\"check\": \"cheap:x\"}\n"
        .to_owned();
    world
        .launcher
        .script("cheap:x", &[Some("fail"), Some("fail")]);

    let gated = world.checks.gate(&world.ctx, &tree(), &landing());

    let runs = world.launcher.commands("runner");
    let cheap = runs.iter().filter(|r| r[1] == "cheap:x").count();
    assert_eq!(cheap, 2, "{runs:?}");
    assert!(!gated.run.passed());
    assert!(
        gated
            .run
            .outcomes
            .contains(&(name("cheap:x"), Outcome::Fail))
    );
    let along = gated
        .run
        .outcomes
        .iter()
        .filter(|(c, o)| c.family() == "along" && *o == Outcome::Pass)
        .count();
    // The long family either ran its one command whole or never started it.
    assert_eq!(along + gated.run.skipped as usize, 3, "{gated:?}");
}

/// The checks of `family` in the tree as `world` lists them, and the opened tree.
fn listed(world: &World, family: &str) -> (Checks, OpenTree, Vec<(Keyed, Option<CachedResult>)>) {
    let (checks, open) = world.checks.open(&world.ctx, &tree()).unwrap();
    let mut run = CheckRun::default();
    let prepared = checks.prepare(&world.ctx, &open, &[family], &landing(), &mut run);
    let items = prepared
        .into_iter()
        .flat_map(|p| p.keyed)
        .map(|k| (k, None))
        .collect();
    (checks, open, items)
}

/// The gate runs its families at once, sharing one stop flag: a family that has not yet
/// started when another family's failure is confirmed starts no command and counts its checks
/// as skipped.
#[test]
fn a_raised_stop_flag_starts_no_command() {
    let world = world(&family("unit", ""), &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"unit:a\"}\n{\"check\": \"unit:b\"}\n".to_owned();
    let (checks, open, items) = listed(&world, "unit");
    let stop = AtomicBool::new(true);
    let mut run = CheckRun::default();

    checks.execute(
        &world.ctx,
        &open,
        "unit",
        items,
        &landing(),
        &mut run,
        Some(crate::checks::execute::Stop::fail_fast(&stop)),
    );

    assert!(world.launcher.commands("runner").is_empty());
    assert_eq!(run.skipped, 2);
    assert!(!run.passed());
}

/// A failure confirmed by its rerun raises the flag the gate's other families read.
#[test]
fn a_confirmed_failure_raises_the_stop_flag() {
    let world = world(&family("unit", ""), &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = "{\"check\": \"unit:a\"}\n".to_owned();
    world
        .launcher
        .script("unit:a", &[Some("fail"), Some("fail")]);
    let (checks, open, items) = listed(&world, "unit");
    let stop = AtomicBool::new(false);
    let mut run = CheckRun::default();

    checks.execute(
        &world.ctx,
        &open,
        "unit",
        items,
        &landing(),
        &mut run,
        Some(crate::checks::execute::Stop::fail_fast(&stop)),
    );

    assert!(stop.load(std::sync::atomic::Ordering::SeqCst));
    assert_eq!(run.outcomes, [(name("unit:a"), Outcome::Fail)]);
}

/// Within one family, a check left unreported was tried again after another check's failure
/// had been confirmed, though the landing was already refused.
#[test]
fn a_confirmed_failure_stops_the_retries_of_an_unreported_check() {
    let world = world(&family("unit", ""), &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"unit:a\"}\n{\"check\": \"unit:b\"}\n".to_owned();
    world
        .launcher
        .script("unit:a", &[Some("fail"), Some("fail")]);
    world.launcher.script("unit:b", &[None, None, None]);

    let gated = world.checks.gate(&world.ctx, &tree(), &landing());

    assert_eq!(world.launcher.commands("runner").len(), 2);
    assert_eq!(gated.run.outcomes, [(name("unit:a"), Outcome::Fail)]);
    assert_eq!(gated.run.skipped, 1);
    assert!(!gated.run.passed());
}

/// A refused landing keeps the families its gate finished. `unit` fails with `unit:b` never
/// answered, and `other` passes, so only `other` counts, whether or not the gate streams.
#[test]
fn a_failed_gate_names_only_the_families_it_judged_to_the_end() {
    let manifest = [
        DEPS.to_owned(),
        family("other", ""),
        family("unit", "\"deps\""),
    ]
    .join("\n");
    for stream in [false, true] {
        let mut world = world(&manifest, &["src/a.py"], FakeHistory::default());
        world.ctx.config.gate.stream_fail_fast = stream;
        *world.launcher.listing.lock().unwrap() =
            "{\"check\": \"other:a\"}\n{\"check\": \"unit:a\"}\n{\"check\": \"unit:b\"}\n"
                .to_owned();
        world
            .launcher
            .script("unit:a", &[Some("fail"), Some("fail")]);
        world.launcher.script("unit:b", &[None, None, None]);

        let gated = world.checks.gate(&world.ctx, &tree(), &landing());

        assert!(!gated.run.passed());
        let finished: Vec<_> = gated.finished.iter().map(String::as_str).collect();
        assert_eq!(finished, ["other"], "stream {stream}: {gated:?}");
    }
}

/// `ignite test` is not the gate: it gives every check it was asked for a verdict.
#[test]
fn outside_the_gate_an_unreported_check_is_still_tried_three_times() {
    let world = world(&family("unit", ""), &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"unit:a\"}\n{\"check\": \"unit:b\"}\n".to_owned();
    world
        .launcher
        .script("unit:a", &[Some("fail"), Some("fail")]);
    world.launcher.script("unit:b", &[None, None, None]);

    let run = world.checks.run(
        &world.ctx,
        &tree(),
        &[name("unit:a"), name("unit:b")],
        &options(false),
    );

    assert_eq!(world.launcher.commands("runner").len(), 3);
    assert_eq!(run.skipped, 0);
    assert_eq!(run.outcomes.len(), 2);
}

#[test]
fn a_confirmed_failure_drains_the_batch_and_cancels_the_queued_build_for_check_and_land() {
    use crate::steps::{Kind, Work};
    for verb in ["check", "land"] {
        let heavy =
            family("other", "\"deps\"").replace("always = true", "always = true\nlist_needs = []");
        // The resource keeps this family outside the no-build pre-pass.
        // Both families must reach the execution queue before the failure.
        let light =
            family("unit", "").replace("always = true", "always = true\nresources = [\"local\"]");
        let manifest = [DEPS.into(), heavy, light].concat();
        let mut world = world(&manifest, &["src/a.py"], FakeHistory::default());
        world.ctx.config.gate.zero_extra_builds = true;
        world.ctx.config.gate.stream_fail_fast = true;
        world.git.set_tree_id(&world.dir, "exact-a");
        *world.launcher.listing.lock().unwrap() = ["unit:a", "unit:b", "unit:c", "other:d"]
            .map(|check| format!(r#"{{"check":"{check}"}}"#))
            .join("\n");
        for check in ["unit:a", "unit:b"] {
            world.launcher.script(check, &[Some("fail"), Some("fail")]);
        }
        let options = RunOptions {
            verb: verb.to_owned(),
            ..landing()
        };
        let gate = |options: &RunOptions| {
            let activity = crate::steps::global().begin(Kind::Verb(verb.into()), Work::default());
            let _activity = activity.enter();
            let heard = activity.subscribe();
            let result = world.checks.gate(&world.ctx, &tree(), options);
            (result, heard.try_iter().collect::<Vec<_>>())
        };
        let (gated, events) = gate(&options);
        assert_eq!(gated.run.skipped, 1, "{gated:?}");
        assert!(world.builds.requests().is_empty(), "{events:?}");
        assert_eq!(outcome(&gated.run, "unit:c"), Outcome::Pass);
        assert_eq!(outcome(&gated.run, "unit:a"), Outcome::Fail);
        assert_eq!(outcome(&gated.run, "unit:b"), Outcome::Fail);
        assert_eq!(
            events
                .iter()
                .filter(|text| text.starts_with("failed "))
                .count(),
            1
        );
        assert!(
            events
                .iter()
                .any(|text| text.starts_with("First confirmed failure · unit:a · src/a.py:3")),
            "{events:?}"
        );
        assert!(
            events
                .iter()
                .any(|text| text.starts_with("Gate summary · unit · 2 failed")
                    && text.contains("unit:b")),
            "{events:?}"
        );
        let other = if verb == "check" {
            landing()
        } else {
            RunOptions {
                verb: "check".into(),
                ticket: None,
                ..landing()
            }
        };
        let (same, retry) = gate(&other);
        assert!(
            retry
                .iter()
                .any(|text| text.starts_with("Previous gate on these files")
                    && text.contains("unit:b")),
            "{retry:?}"
        );
        assert!(!same.run.passed());
        world.git.set_tree_id(&world.dir, "exact-b");
        world
            .git
            .set_object("src", Oid::new("b".repeat(40)).unwrap());
        let (repaired, next) = gate(&options);
        assert!(
            !next.iter().any(|text| text.starts_with("Previous gate")),
            "{next:?}"
        );
        assert!(repaired.run.passed(), "{repaired:?}");
        assert_eq!(repaired.run.from_cache, 0, "{repaired:?}");
        assert!(!world.builds.requests().is_empty());
    }
}

#[test]
fn restoring_files_after_an_edit_during_drain_cannot_resurrect_its_pass_or_failure() {
    let mut world = world(&family("unit", ""), &["src/a.py"], FakeHistory::default());
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.gate.stream_fail_fast = true;
    world.git.set_tree_id(&world.dir, "original");
    *world.launcher.listing.lock().unwrap() =
        "{\"check\":\"unit:a\"}\n{\"check\":\"unit:b\"}".into();
    world
        .launcher
        .script("unit:a", &[Some("fail"), Some("fail")]);
    let git = world.git.clone();
    let dir = world.dir.clone();
    let calls = AtomicU64::new(0);
    *world.launcher.on_run.lock().unwrap() = Some(Box::new(move || {
        if calls.fetch_add(1, Ordering::SeqCst) == 1 {
            git.set_tree_id(&dir, "edited-during-rerun");
        }
    }));
    let mixed = world.checks.gate(&world.ctx, &tree(), &landing());
    assert!(!mixed.run.passed());
    assert!(
        mixed
            .run
            .incomplete_families
            .iter()
            .any(|(cause, _)| cause.contains("source changed")),
        "{mixed:?}"
    );
    assert!(mixed.run.passed_keys.is_empty());
    assert!(mixed.run.failed_keys.is_empty());
    *world.launcher.on_run.lock().unwrap() = None;
    world.git.set_tree_id(&world.dir, "original");
    let repaired = world.checks.gate(&world.ctx, &tree(), &landing());
    assert!(repaired.run.passed(), "{repaired:?}");
    assert_eq!(repaired.run.from_cache, 0, "{repaired:?}");
    assert_eq!(repaired.run.ran, 2);
}

/// A check whose manifest entry is invalid here stops the gate. Once the landing leaves it to
/// its replay, the gate goes on without it, and the rest of the family runs.
#[test]
fn a_check_that_cannot_be_keyed_does_not_stop_a_gate_that_leaves_it_out() {
    let mut world = world(&family("unit", ""), &["src/a.py"], FakeHistory::default());
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.gate.stream_fail_fast = true;
    world.git.set_tree_id(&world.dir, "original");
    *world.launcher.listing.lock().unwrap() =
        "{\"check\":\"unit:a\"}\n{\"check\":\"unit:b\",\"inputs\":[\"gone.py\"]}".into();
    let refused = world.checks.gate(&world.ctx, &tree(), &landing());
    assert_eq!(refused.incomplete_checks().unwrap()[0].as_str(), "unit:b");

    let ticket = landing().ticket.unwrap();
    let excused = [(name("unit:b"), ticket)].into();
    let gated = (world.checks).gate_carrying(&world.ctx, &tree(), &landing(), None, &excused);

    assert!(gated.run.passed(), "{gated:?}");
    assert_eq!(outcome(&gated.run, "unit:a"), Outcome::Pass);
}

/// Another check writes over a file while `unit:a` reads it, and puts it back. Only `unit:a`
/// loses its answer: the files are again what the gate judged, so the other check's pass counts.
#[test]
fn a_file_changed_and_restored_during_the_gate_costs_only_the_checks_that_read_it() {
    let unit = family("unit", "").replace("[\"src\"]", "[\"src/a.py\"]");
    let other = family("other", "").replace("[\"src\"]", "[\"data/core.json\"]");
    let files = ["src/a.py", "data/core.json"];
    let mut world = world(&[unit, other].concat(), &files, FakeHistory::default());
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.gate.stream_fail_fast = true;
    world.git.set_tree_id(&world.dir, "original");
    let (git, launcher) = (world.git.clone(), world.launcher.clone());
    let (kept, drafted) = ("a".repeat(40), "b".repeat(40));
    git.set_object("src/a.py", Oid::new(kept).unwrap());
    git.set_object("data/core.json", Oid::new("c".repeat(40)).unwrap());
    *launcher.listing.lock().unwrap() = "{\"check\":\"unit:a\"}\n{\"check\":\"other:b\"}".into();
    *launcher.on_run.lock().unwrap() = Some(Box::new(move || {
        git.set_object("src/a.py", Oid::new(drafted.clone()).unwrap());
    }));

    let gated = world.checks.gate(&world.ctx, &tree(), &landing());

    assert!(!gated.run.passed());
    assert!(gated.run.incomplete_families.is_empty(), "{gated:?}");
    assert_eq!(outcome(&gated.run, "unit:a"), Outcome::Incomplete);
    assert_eq!(outcome(&gated.run, "other:b"), Outcome::Pass);
    assert_eq!(gated.incomplete_checks().unwrap().len(), 1);
    assert!(gated.incomplete_text().contains("src/a.py"), "{gated:?}");
    assert!(!gated.finished.contains("unit"), "{gated:?}");
    assert!(gated.finished.contains("other"), "{gated:?}");
    assert_eq!(gated.run.passed_keys.len(), 1);
}

#[test]
fn either_rollback_switch_restores_the_check_verbs_full_report() {
    for (limited, stream) in [(false, false), (true, false), (false, true)] {
        let manifest = [DEPS.into(), family("other", "\"deps\""), family("unit", "")].concat();
        let mut world = world(&manifest, &["src/a.py"], FakeHistory::default());
        world.ctx.config.gate.zero_extra_builds = limited;
        world.ctx.config.gate.stream_fail_fast = stream;
        *world.launcher.listing.lock().unwrap() =
            "{\"check\":\"unit:a\"}\n{\"check\":\"other:b\"}".into();
        for check in ["unit:a", "other:b"] {
            world.launcher.script(check, &[Some("fail"), Some("fail")]);
        }
        let options = RunOptions {
            verb: "check".into(),
            ..landing()
        };
        let result = world.checks.gate(&world.ctx, &tree(), &options);
        assert_eq!(result.run.failures.len(), 2, "{result:?}");
    }
}
