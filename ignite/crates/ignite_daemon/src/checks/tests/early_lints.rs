//! A landing's gate runs its lint checks beside the listing builds, and a lint failure ends them.

use ignite_core::protocol::hub::RunStage;
use ignite_core::traits::{BuildFor, BuildResult, Builds, Reserve};

use std::sync::Condvar;

use super::*;
use crate::sched::{Beside, GrantRequest, Ledger, Limits};

fn tree() -> TreeId {
    TreeId::new("tree-01").unwrap()
}

fn landing() -> RunOptions {
    RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        ..options(false)
    }
}

fn family(name: &str, needs: &str, more: &str) -> String {
    format!(
        "[family.{name}]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
         always = true\nneeds = [{needs}]\nlist = \"lister\"\nrun = \"runner {{checks}}\"\n\
         inputs = [\"src\"]\n{more}"
    )
}

/// `lint` needs a build to run, but not to be listed. `types` compiles in its adapter.
/// `source` only reads the tree. `unit` is listed only once `deps` is built.
fn manifest(early: bool) -> String {
    let product = |name: &str| {
        format!(
            "[product.{name}]\nbuild = \"make {name}\"\ninputs = [\"src\"]\noutputs = [\"{name}\"]\n"
        )
    };
    let lint = format!("builds = true\nearly = {early}\n");
    [
        product("deps"),
        product("compiled"),
        family("lint", "\"compiled\"", &format!("list_needs = []\n{lint}")),
        family(
            "types",
            "",
            &format!("compiles_in_adapter = true\nearly = {early}\n"),
        ),
        family(
            "source",
            "",
            &format!("gate_list_paths = [\"**\"]\nearly = {early}\n"),
        ),
        family("unit", "\"deps\"", ""),
    ]
    .join("\n")
}

const LISTING: &str = concat!(
    "{\"check\": \"lint:a\"}\n",
    "{\"check\": \"types:b\"}\n",
    "{\"check\": \"source:ownership\"}\n",
    "{\"check\": \"unit:c\"}\n",
);

#[derive(Clone, Copy, PartialEq, Eq)]
enum How {
    Succeeds,
    Fails,
    /// Runs until the gate no longer wants it.
    UntilLeft,
}

/// Builds `deps` and `compiled` as told. Neither ends before both have begun when the gate runs
/// its lint checks beside its listing.
struct TwoBuilds {
    deps: How,
    compiled: How,
    together: bool,
    asked: Mutex<Vec<(String, Option<Reserve>)>>,
    began: Condvar,
    left: Mutex<Vec<String>>,
}

impl TwoBuilds {
    fn new(deps: How, compiled: How, together: bool) -> Arc<Self> {
        Arc::new(Self {
            deps,
            compiled,
            together,
            asked: Mutex::default(),
            began: Condvar::new(),
            left: Mutex::default(),
        })
    }
}

impl Builds for TwoBuilds {
    fn ensure(&self, _: &TreeId, _: &str, _: &[String]) -> BuildResult {
        unreachable!("the gate says whom each build is for")
    }

    fn ensure_for(&self, _: &TreeId, product: &str, _: &[String], who: &BuildFor) -> BuildResult {
        let mut asked = self.asked.lock().unwrap();
        if asked.iter().any(|(name, _)| name == product) {
            return BuildResult::Current;
        }
        asked.push((product.to_owned(), who.reserve));
        self.began.notify_all();
        if self.together {
            // The limit only stops a hang.
            let limit = std::time::Duration::from_secs(120);
            let both = |asked: &mut Vec<_>| asked.len() < 2;
            let (held, late) = self.began.wait_timeout_while(asked, limit, both).unwrap();
            assert!(!late.timed_out(), "{product} built alone");
            drop(held);
        } else {
            drop(asked);
        }
        let how = if product == "deps" {
            self.deps
        } else {
            self.compiled
        };
        if how == How::Succeeds {
            return BuildResult::Built {
                usage: Usage::default(),
                units: Vec::new(),
            };
        }
        if how == How::UntilLeft {
            while !crate::steps::leave::left() {
                std::thread::yield_now();
            }
            self.left.lock().unwrap().push(product.to_owned());
        }
        BuildResult::Failed {
            output: PathBuf::from(product),
            usage: Usage::default(),
        }
    }

    fn has_built(&self, _: &TreeId, _: &str) -> bool {
        true
    }

    fn forget(&self, _: &TreeId) {}
}

/// `stream` is how the fleet's gates run: they build only what their always set needs, and
/// report the first failure at once.
fn gate(early: bool, stream: bool, builds: &Arc<TwoBuilds>, failing: &[&str]) -> (World, GateRun) {
    let mut world = world(&manifest(early), &["src/a.py"], FakeHistory::default());
    LISTING.clone_into(&mut world.launcher.listing.lock().unwrap());
    for check in failing {
        world.launcher.script(check, &[Some("fail"), Some("fail")]);
    }
    world.ctx.builds = builds.clone();
    world.ctx.config.gate.zero_extra_builds = stream;
    world.ctx.config.gate.stream_fail_fast = stream;
    world.git.set_tree_id(&world.dir, "tree-1");
    let gated = world.checks.gate(&world.ctx, &tree(), &landing());
    (world, gated)
}

/// A source rule can fail while another family's listing waits for a build. The gate still
/// reports the type check and the compiled lint if they fail too.
#[test]
fn a_source_failure_ends_the_listing_build_and_names_every_lint_failure() {
    for (stream, failing) in [
        (false, &["lint:a", "source:ownership", "types:b"][..]),
        (true, &["lint:a", "source:ownership", "types:b"][..]),
        (true, &["source:ownership"][..]),
    ] {
        let builds = TwoBuilds::new(How::UntilLeft, How::Succeeds, true);
        let (world, gated) = gate(true, stream, &builds, failing);

        assert!(!gated.run.passed());
        assert_eq!(*builds.left.lock().unwrap(), ["deps"]);
        let mut failed: Vec<_> = gated
            .run
            .failures
            .iter()
            .map(|f| f.check.as_str())
            .collect();
        failed.sort_unstable();
        assert_eq!(failed, failing);
        // The build that was ended is no fault of the change.
        assert!(gated.run.build_failures.is_empty(), "{gated:?}");
        assert!(gated.run.incomplete_families.is_empty(), "{gated:?}");
        assert_eq!(gated.run.unlisted, ["unit"]);
        let ran = world.launcher.commands("runner");
        assert!(!ran.iter().flatten().any(|arg| arg == "unit:c"), "{ran:?}");
        let stages: Vec<_> = gated
            .run
            .stages
            .iter()
            .map(|stage| format!("{stage:?}"))
            .collect();
        assert!(stages.iter().any(|s| s.contains("linting")), "{stages:?}");
    }
}

/// The compiled lint fails after the style pre-pass. A retry can keep the style and source passes
/// without skipping the failed build or the cancelled listing.
#[test]
fn a_build_failure_keeps_the_completed_prepass_families() {
    let manifest = manifest(true) + &family("style", "", "");
    let mut world = world(&manifest, &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = LISTING.to_owned() + "{\"check\":\"style:a\"}\n";
    world.ctx.builds = TwoBuilds::new(How::UntilLeft, How::Fails, true);
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.gate.stream_fail_fast = true;
    world.git.set_tree_id(&world.dir, "tree-1");
    world
        .launcher
        .script("types:b", &[Some("fail"), Some("fail")]);

    let gated = world.checks.gate(&world.ctx, &tree(), &landing());

    assert!(!gated.run.passed(), "{gated:?}");
    assert!(gated.has_incomplete(), "{gated:?}");
    assert_eq!(gated.run.build_failures[0].0, "compiled");
    assert_eq!(
        gated.finished,
        BTreeSet::from(["source".to_owned(), "style".to_owned()])
    );
    assert_eq!(gated.run.unlisted, ["unit"]);
}

/// A fault that the listing finds still refuses the landing without waiting for a lint's build.
#[test]
fn a_listing_fault_ends_the_lint_checks() {
    for stream in [false, true] {
        let builds = TwoBuilds::new(How::Fails, How::UntilLeft, true);
        let (_, gated) = gate(true, stream, &builds, &[]);

        assert!(!gated.run.passed());
        assert_eq!(*builds.left.lock().unwrap(), ["compiled"]);
        let failed: Vec<_> = gated.run.build_failures.iter().map(|(p, _)| p).collect();
        assert_eq!(failed, ["deps"]);
        assert!(gated.run.failures.is_empty(), "{gated:?}");
    }
}

#[test]
fn passing_lints_run_once_and_the_gate_runs_the_same_checks_as_before() {
    let ran = |early: bool, stream: bool| {
        let builds = TwoBuilds::new(How::Succeeds, How::Succeeds, early);
        let (world, gated) = gate(early, stream, &builds, &[]);
        assert!(gated.run.passed(), "{gated:?}");
        let mut checks: Vec<String> = world
            .launcher
            .commands("runner")
            .into_iter()
            .flat_map(|args| args.into_iter().skip(1))
            .collect();
        checks.sort();
        let mut outcomes = gated.run.outcomes.clone();
        outcomes.sort_by(|a, b| a.0.cmp(&b.0));
        (checks, outcomes)
    };
    for stream in [false, true] {
        let early = ran(true, stream);
        assert_eq!(early.0, ["lint:a", "source:ownership", "types:b", "unit:c"]);
        assert_eq!(early, ran(false, stream));
    }
}

/// The gate says which part each build belongs to, and the scheduler then lets both parts
/// together hold what one command may hold, lint checks first.
#[test]
fn lints_beside_the_listing_take_no_core_beyond_one_commands() {
    let builds = TwoBuilds::new(How::Succeeds, How::Succeeds, true);
    gate(true, true, &builds, &[]);
    let mut asked = builds.asked.lock().unwrap().clone();
    asked.sort_by(|a, b| a.0.cmp(&b.0));
    let part = |name: &str, reserve| (name.to_owned(), Some(reserve));
    assert_eq!(
        asked,
        [
            part("compiled", Reserve::LandingLint),
            part("deps", Reserve::LandingListing)
        ]
    );

    let limits = Limits {
        cores: 12,
        reserved: 0,
        tip_build: 0,
        floor: ignite_core::capacity::Floor { batch: 0, tip: 0 },
        one_session: false,
        resources: BTreeMap::new(),
    };
    let most = limits.max_per_command();
    assert_eq!(most, 8);
    let build = |lint: bool| GrantRequest {
        class: Class::Land,
        cores: 12,
        resources: Vec::new(),
        memory_mb: None,
        shrinks: true,
        grows: false,
        cores_file: Some("/runs/build/cores".into()),
        reserve: None,
        priority_ticket: None,
        urgency: None,
        run: false,
        beside: Some(Beside { tree: tree(), lint }),
    };
    let at = |second: i64| Timestamp::from_millis(second * 1000);
    let mut ledger = Ledger::new(limits);
    let mut sizes = BTreeMap::new();
    let mut step = |ledger: &mut Ledger, second| {
        let step = ledger.step(at(second));
        sizes.extend(step.granted.iter().map(|g| (g.id, g.cores)));
        sizes.extend(step.resized);
        let held: u32 = sizes.values().sum();
        assert!(held <= most, "at {second} s: {sizes:?}");
        sizes.clone()
    };
    let listing = ledger.enqueue(build(false), at(0));
    assert_eq!(step(&mut ledger, 0), BTreeMap::from([(listing, 8)]));
    // The lint check gets the listing build's cores, one at a time, down to its last.
    let lint = ledger.enqueue(build(true), at(1));
    for second in 1..20 {
        step(&mut ledger, second);
    }
    let shared = BTreeMap::from([(listing, 1), (lint, 7)]);
    assert_eq!(step(&mut ledger, 20), shared);
    // A second listing command starts nothing while the landing holds all it may.
    let more = ledger.enqueue(build(false), at(21));
    assert_eq!(step(&mut ledger, 21), shared);
    // Other landings are not held back by it.
    let other = ledger.enqueue(
        GrantRequest {
            beside: None,
            cores: 4,
            ..build(false)
        },
        at(22),
    );
    let granted = ledger.step(at(22)).granted;
    assert_eq!((granted[0].id, granted[0].cores), (other, 4));
    // Once the lint check has ended, the listing goes on as any other work.
    ledger.release(lint);
    ledger.release(other);
    let after = ledger.step(at(23));
    assert_eq!(after.granted[0].id, more);
}

/// An always-set family with `compiles_in_adapter = true` compiles inside its adapter, so the
/// fast pre-pass does not run it serially before other families' listing builds. With
/// `early = true`, it runs beside the listing build instead.
#[test]
fn a_compiling_adapter_lint_skips_the_fast_prepass_and_runs_beside_listing() {
    let manifest = [
        "[product.deps]\nbuild = \"make deps\"\ninputs = [\"src\"]\noutputs = [\"deps\"]\n",
        &family("lint", "", "compiles_in_adapter = true\nearly = true\n"),
        &family("unit", "\"deps\"", ""),
    ]
    .join("\n");
    let world = world(&manifest, &["src/a.rs"], FakeHistory::default());
    let lint = &world.checks.settings.manifest.families["lint"].family;
    assert!(
        !world
            .checks
            .is_fast_prepass(lint, &["src/a.rs".to_owned()], &BTreeSet::new()),
        "a compiles_in_adapter family must not block builds in the fast pre-pass"
    );
    "{\"check\": \"lint:a\"}\n{\"check\": \"unit:c\"}\n"
        .clone_into(&mut world.launcher.listing.lock().unwrap());
    world.git.set_tree_id(&world.dir, "tree-1");
    let gated = world.checks.gate(&world.ctx, &tree(), &landing());
    assert!(gated.run.passed(), "{gated:?}");
    let stages: Vec<_> = gated
        .run
        .stages
        .iter()
        .map(|stage| format!("{stage:?}"))
        .collect();
    assert!(stages.iter().any(|s| s.contains("linting")), "{stages:?}");
}

/// The gate of a landing on a base older than the tip is run again on a newer base once a
/// listing fails, so it waits for no other build and begins none. `deps` is what `unit` needs to
/// be listed, `compiled` what `lint` needs to run.
#[test]
fn a_listing_fault_ends_a_gate_that_will_run_again_and_keeps_the_fault() {
    for (early, deps, compiled) in [
        (false, How::UntilLeft, How::Succeeds),
        (true, How::Succeeds, How::UntilLeft),
    ] {
        let broken = "[family.bad]\nkind = \"regression\"\nadapter = \"jsonl\"\n\
                      platforms = \"any\"\nalways = true\nlist = \"broken\"\n\
                      run = \"runner {checks}\"\ninputs = [\"src\"]\n";
        let manifest = manifest(early) + broken;
        let mut world = world(&manifest, &["src/a.py"], FakeHistory::default());
        LISTING.clone_into(&mut world.launcher.listing.lock().unwrap());
        let builds = TwoBuilds::new(deps, compiled, false);
        world.ctx.builds = builds.clone();
        world.ctx.config.gate.zero_extra_builds = true;
        world.ctx.config.gate.stream_fail_fast = true;
        world.git.set_tree_id(&world.dir, "tree-1");

        let preparation = crate::checks::GatePreparation {
            history: &Arc::default(),
            seed: None,
            ends_at_fault: true,
        };
        let gated = world.checks.gate_carrying_with_history(
            &world.ctx,
            &tree(),
            &landing(),
            None,
            &crate::checks::Excused::new(),
            preparation,
        );

        let unlisted: Vec<_> = gated.run.incomplete_families.iter().map(|f| &f.0).collect();
        assert_eq!(unlisted, ["bad"], "{gated:?}");
        // What was ended is no fault of the change.
        assert!(gated.run.build_failures.is_empty(), "{gated:?}");
        assert!(gated.run.listing_build_failures.is_empty(), "{gated:?}");
        assert!(gated.run.failures.is_empty(), "{gated:?}");
        assert!(!gated.finished.contains("unit"), "{gated:?}");
        if !early {
            let asked = builds.asked.lock().unwrap();
            assert!(
                asked.iter().all(|(name, _)| name != "compiled"),
                "{asked:?}"
            );
        }
    }
}
