//! The landing gate of a ticket that repairs a release train, or that adapts such a repair to
//! staging, runs what only it can prove and leaves the rest to the train.

use super::*;
use ignite_core::protocol::hub::TrainGate;

/// `lint`, `clip` and `suite` are all in the always set. `clip` is a lint whose verdict is a
/// build, as clippy's is, but `suite` runs what `binary` compiles.
/// `unit` names the stage in its command, so a gate and a train store its results apart.
/// `slow` needs a compiled product to be listed, as the oracle's checks do, and reads no source.
const MANIFEST: &str = r#"
[product.binary]
build = "make binary"
inputs = ["src"]
outputs = ["out"]
compiles = true

[family.lint]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
list = "lister --lint"
run = "runner {checks}"
inputs = ["src"]

[family.clip]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
builds = true
needs = ["binary"]
list = "lister --clip"
run = "runner {checks}"
inputs = ["src"]

[family.suite]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
needs = ["binary"]
list = "lister --suite"
run = "runner {checks}"
inputs = ["src"]

[family.unit]
kind = "regression"
adapter = "jsonl"
platforms = "any"
list = "lister --{stage}"
run = "runner {checks}"
inputs = ["src"]

[family.bench]
stage = "nightly"
legacy_stage = "after-master"
cpu_minutes = 1.0
kind = "regression"
adapter = "jsonl"
platforms = "any"
list = "lister --bench"
run = "runner {checks}"
inputs = ["src"]

[product.table]
build = "make table"
inputs = ["data"]
outputs = ["table"]
compiles = true

[family.slow]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["table"]
list = "lister --slow"
run = "runner {checks}"
inputs = ["data"]
"#;

const LISTING: &str = r#"{"check":"lint:style"}
{"check":"clip:workspace"}
{"check":"suite:slow"}
{"check":"unit:broken"}
{"check":"unit:displaced"}
{"check":"unit:reader","inputs":["data/core.json"]}
{"check":"unit:other"}
{"check":"bench:startup"}
{"check":"slow:case"}"#;

const TICKET: &str = "tk.7";

fn fixture(gate: Option<TrainGate>) -> World {
    let mut world = world(MANIFEST, &["src/a.py"], FakeHistory::default());
    for path in ["data", "data/core.json"] {
        let object = Oid::new("b".repeat(40)).unwrap();
        world.git.set_object(path, object);
    }
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.train.enabled = true;
    // Every check in scope is worth an ordinary gate's run.
    world.ctx.config.gate.threshold = 0.0;
    *world.launcher.listing.lock().unwrap() = LISTING.to_owned();
    if let Some(gate) = gate {
        world.hub.set_train_gate(TICKET.parse().unwrap(), gate);
    }
    let tree = TreeId::new("tree-01").unwrap();
    // The conflicted files' checks are found in each family's newest listing.
    world
        .checks
        .run(&world.ctx, &tree, &[name("unit:other")], &options(true));
    world.launcher.runs.lock().unwrap().clear();
    world
}

fn land(world: &World) -> GateRun {
    let landing = RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        rerun: false,
        ticket: Some(TICKET.parse().unwrap()),
        session: None,
        reserve: None,
    };
    let tree = TreeId::new("tree-01").unwrap();
    world.checks.gate(&world.ctx, &tree, &landing)
}

fn ran(gated: &GateRun) -> Vec<&str> {
    let mut ran: Vec<_> = gated.run.outcomes.iter().map(|(c, _)| c.as_str()).collect();
    ran.sort_unstable();
    ran
}

fn repair() -> TrainGate {
    TrainGate {
        failed: vec![name("unit:broken")],
        witnesses: vec![name("unit:displaced")],
        conflicts: Vec::new(),
    }
}

#[test]
fn an_ordinary_landing_runs_the_whole_gate() {
    let world = fixture(None);
    let gated = land(&world);
    assert!(gated.run.passed(), "{gated:?}");
    let ran = ran(&gated);
    assert!(
        ran.contains(&"lint:style") && ran.contains(&"suite:slow"),
        "{ran:?}"
    );
}

#[test]
fn a_repairs_gate_runs_lints_the_failed_checks_and_the_witnesses() {
    let world = fixture(Some(repair()));
    let gated = land(&world);
    assert!(gated.run.passed(), "{gated:?}");
    assert_eq!(
        ran(&gated),
        [
            "clip:workspace",
            "lint:style",
            "unit:broken",
            "unit:displaced"
        ]
    );
    let text = verbs::render(&verbs::gate_lines(&gated));
    assert!(text.contains("left to the next generation"), "{text}");
    assert!(text.contains("suite"), "{text}");
}

#[test]
fn an_adaptations_gate_also_runs_the_checks_that_cover_the_conflicted_files() {
    let world = fixture(Some(TrainGate {
        failed: vec![name("unit:broken")],
        witnesses: Vec::new(),
        conflicts: vec!["data/core.json".into()],
    }));
    let gated = land(&world);
    assert!(gated.run.passed(), "{gated:?}");
    assert_eq!(
        ran(&gated),
        ["clip:workspace", "lint:style", "unit:broken", "unit:reader"]
    );
}

#[test]
fn a_repair_whose_failed_check_still_fails_does_not_pass() {
    let world = fixture(Some(repair()));
    world
        .launcher
        .script("unit:broken", &[Some("fail"), Some("fail")]);
    let gated = land(&world);
    assert!(!gated.run.passed(), "{gated:?}");
    assert_eq!(outcome(&gated.run, "unit:broken"), Outcome::Fail);
}

/// The repair of train 33 ran a 35-minute benchmark that no generation of the train would run,
/// because a landing in the train had named it as a displaced catch. A repair of the benchmark
/// itself still proves it.
#[test]
fn a_repairs_gate_leaves_a_displaced_nightly_check_to_the_sweep_unless_it_failed() {
    let mut gate = repair();
    gate.witnesses.push(name("bench:startup"));
    let gated = land(&fixture(Some(gate.clone())));
    assert!(gated.run.passed(), "{gated:?}");
    assert!(!ran(&gated).contains(&"bench:startup"), "{gated:?}");
    assert!(ran(&gated).contains(&"unit:displaced"), "{gated:?}");

    gate.failed.push(name("bench:startup"));
    let gated = land(&fixture(Some(gate)));
    assert!(ran(&gated).contains(&"bench:startup"), "{gated:?}");
}

/// Train 31's second generation ran seven checks that its repair should have proved.
#[test]
fn the_next_generation_reuses_what_the_repairs_gate_ran() {
    let world = fixture(Some(repair()));
    assert!(land(&world).run.passed());
    let before = world.launcher.commands("runner").len();
    let generation = RunOptions {
        class: Class::Tip,
        stage: RunStage::TipBefore,
        ..options(false)
    };
    let tree = TreeId::new("tree-01").unwrap();
    let proved = [name("unit:broken"), name("unit:displaced")];
    let run = world.checks.run(&world.ctx, &tree, &proved, &generation);
    assert!(run.passed(), "{run:?}");
    assert_eq!(run.outcomes.len(), 2);
    let commands = world.launcher.commands("runner");
    assert_eq!(commands.len(), before, "{commands:?}");
}

/// A check the change deleted is the next generation's to drop, and does not refuse the landing.
#[test]
fn a_failed_check_that_is_gone_does_not_hold_the_repair() {
    let mut gate = repair();
    gate.failed.push(name("unit:deleted"));
    let gated = land(&fixture(Some(gate)));
    assert!(gated.run.passed(), "{gated:?}");
    assert_eq!(
        ran(&gated),
        [
            "clip:workspace",
            "lint:style",
            "unit:broken",
            "unit:displaced"
        ]
    );
}

/// While the oracle's checks were listed, the gate of train 33's repair started no build for 16
/// minutes. Here the listing ends only once every other check has started.
#[test]
fn a_slow_listing_holds_up_only_its_own_checks() {
    let mut gate = repair();
    gate.witnesses.push(name("slow:case"));
    let world = fixture(Some(gate));
    let listed = Arc::new(Gate::default());
    *world.launcher.held_list.lock().unwrap() = Some(("--slow".to_owned(), listed.clone()));
    let launcher = Arc::downgrade(&world.launcher);
    *world.launcher.on_run.lock().unwrap() = Some(Box::new(move || {
        let started = launcher.upgrade().unwrap().commands("runner").concat();
        let others = [
            "lint:style",
            "clip:workspace",
            "unit:broken",
            "unit:displaced",
        ];
        if others.iter().all(|c| started.iter().any(|s| s == c)) {
            listed.open();
        }
    }));
    let gated = land(&world);
    assert!(gated.run.passed(), "{gated:?}");
    assert!(ran(&gated).contains(&"slow:case"), "{gated:?}");
}

/// What the train proved at its head stays proved for the checks that read nothing the repair
/// changed: neither their product nor the checks run again.
#[test]
fn a_repairs_gate_reuses_what_the_train_proved_and_the_repair_did_not_change() {
    let mut gate = repair();
    gate.witnesses.push(name("slow:case"));
    let world = fixture(Some(gate));
    let generation = RunOptions {
        class: Class::Tip,
        stage: RunStage::TipBefore,
        ..options(false)
    };
    let tree = TreeId::new("tree-01").unwrap();
    let verified = [name("slow:case"), name("unit:displaced")];
    let proved = world.checks.run(&world.ctx, &tree, &verified, &generation);
    assert!(proved.passed(), "{proved:?}");
    let tables = || {
        let requests = world.builds.requests();
        requests.iter().filter(|(_, p, _)| p == "table").count()
    };
    let built = tables();
    world.launcher.runs.lock().unwrap().clear();
    // The repair edits the source, which `unit` reads and `slow` does not.
    for path in ["src", "src/a.py"] {
        let edited = Oid::new("e".repeat(40)).unwrap();
        world.git.set_object(path, edited);
    }

    let gated = land(&world);
    assert!(gated.run.passed(), "{gated:?}");
    assert!(ran(&gated).contains(&"slow:case"), "{gated:?}");
    let commands = world.launcher.commands("runner").concat();
    assert!(!commands.contains(&"slow:case".to_owned()), "{commands:?}");
    assert!(
        commands.contains(&"unit:displaced".to_owned()),
        "{commands:?}"
    );
    assert_eq!(tables(), built);
}

/// A build that has started cannot be ended, so none starts before the quick lints have passed.
#[test]
fn a_repair_with_a_failed_lint_starts_no_named_check() {
    let world = fixture(Some(repair()));
    world
        .launcher
        .script("lint:style", &[Some("fail"), Some("fail")]);
    let gated = land(&world);
    assert_eq!(outcome(&gated.run, "lint:style"), Outcome::Fail);
    let failed: Vec<_> = gated.run.failures.iter().map(|f| f.outcome).collect();
    assert_eq!(failed, [Outcome::Fail], "{gated:?}");
    assert!(gated.run.incomplete_families.is_empty(), "{gated:?}");
    let commands = world.launcher.commands("runner").concat();
    assert!(
        !commands.contains(&"unit:broken".to_owned()),
        "{commands:?}"
    );
}

/// A worker that must fix a build check hears of the check that still fails on the train too.
#[test]
fn a_repair_reports_a_failed_build_check_and_a_failed_named_check_together() {
    let world = fixture(Some(repair()));
    let failed = [Some("fail"), Some("fail")];
    world.launcher.script("clip:workspace", &failed);
    world.launcher.script("unit:broken", &failed);
    // The build check ends only once the named check has failed twice.
    let named = Arc::new(Gate::default());
    *world.launcher.held.lock().unwrap() = Some(("clip:workspace".to_owned(), named.clone()));
    let launcher = Arc::downgrade(&world.launcher);
    *world.launcher.on_run.lock().unwrap() = Some(Box::new(move || {
        let commands = launcher.upgrade().unwrap().commands("runner").concat();
        if commands.iter().filter(|c| *c == "unit:broken").count() == 2 {
            named.open();
        }
    }));
    let gated = land(&world);
    assert_eq!(outcome(&gated.run, "clip:workspace"), Outcome::Fail);
    assert_eq!(outcome(&gated.run, "unit:broken"), Outcome::Fail);
    assert!(gated.run.incomplete_families.is_empty(), "{gated:?}");
}
