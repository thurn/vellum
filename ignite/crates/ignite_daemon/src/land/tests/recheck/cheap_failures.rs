//! A landing or repair recheck that fails on a cheap check still runs every other
//! already-selected no-build pre-pass family so one refusal names all of them.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use ignite_core::protocol::hub::RunStage;
use ignite_core::protocol::{Class, Usage};
use ignite_core::traits::{BuildResult, Builds as _, CommandSpec, Launcher, RunResult};
use ignite_store::local::land_refusals;

use super::super::super::env::{ChecksGate, GateTree, LandGate as _};
use super::super::{Landing, Records, world};
use crate::checks::{Excused, GateRun, RunOptions};

/// A minimal launcher that returns a fixed JSONL listing and fails the named checks.
struct Scripted {
    dir: PathBuf,
    listing: &'static str,
    failing: BTreeSet<&'static str>,
    ran: Mutex<Vec<Vec<String>>>,
    next: AtomicUsize,
}

impl Scripted {
    fn new(dir: PathBuf, listing: &'static str, failing: &[&'static str]) -> Arc<Self> {
        std::fs::create_dir_all(&dir).unwrap();
        Arc::new(Self {
            dir,
            listing,
            failing: failing.iter().copied().collect(),
            ran: Mutex::default(),
            next: AtomicUsize::new(0),
        })
    }

    fn ran_check(&self, check: &str) -> bool {
        self.ran
            .lock()
            .unwrap()
            .iter()
            .flatten()
            .any(|arg| arg == check)
    }
}

impl Launcher for Scripted {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        self.ran.lock().unwrap().push(spec.args.clone());
        let out = self.dir.join(format!(
            "out-{}.log",
            self.next.fetch_add(1, Ordering::Relaxed)
        ));
        let program = spec.args.first().map_or("", String::as_str);
        if program == "lister" {
            std::fs::write(&out, self.listing).unwrap();
            return RunResult {
                exit: Some(0),
                output: out,
                usage: Usage::default(),
                hung: false,
            };
        }
        let file = spec
            .env
            .iter()
            .find(|(k, _)| k == crate::checks::adapters::RESULTS_ENV)
            .map_or_else(|| out.clone(), |(_, v)| PathBuf::from(v));
        let mut lines = String::new();
        let mut exit = 0;
        for check in spec.args.iter().skip(1) {
            let outcome = if self.failing.contains(check.as_str()) {
                exit = 1;
                "fail"
            } else {
                "pass"
            };
            let _ = writeln!(lines, "{{\"check\":\"{check}\",\"outcome\":\"{outcome}\"}}");
        }
        std::fs::write(&file, lines).unwrap();
        std::fs::write(&out, "").unwrap();
        RunResult {
            exit: Some(exit),
            output: out,
            usage: Usage::default(),
            hung: false,
        }
    }
}

fn land_options() -> RunOptions {
    RunOptions {
        verb: "land".into(),
        class: Class::Land,
        stage: RunStage::Gate,
        rerun: false,
        ticket: Some("t.1".parse().unwrap()),
        session: None,
        reserve: None,
    }
}

fn manifest_with_fast_and_early() -> &'static str {
    "[product.deps]\nbuild = \"make deps\"\ninputs = [\"src\"]\noutputs = [\"deps\"]\n\
     [family.style]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
     always = true\ninputs = [\"src\"]\nlist = \"lister\"\nrun = \"runner {checks}\"\n\
     [family.lint]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
     always = true\nearly = true\ninputs = [\"src\"]\nlist = \"lister\"\nrun = \"runner {checks}\"\n\
     [family.unit]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
     always = true\nneeds = [\"deps\"]\ninputs = [\"src\"]\nlist = \"lister\"\nrun = \"runner {checks}\"\n"
}

const LISTING: &str = "{\"check\":\"style:a\"}\n{\"check\":\"lint:b\"}\n{\"check\":\"unit:c\"}\n";

#[test]
fn a_fast_prepass_failure_still_reports_early_no_build_failures_without_building() {
    let (mut ctx, checks, git, _, builds) = crate::checks::tests::tip_test_world(
        manifest_with_fast_and_early(),
        &["src/a.rs"],
        LISTING,
    );
    let launcher = Scripted::new(ctx.repo.join("out"), LISTING, &["style:a", "lint:b"]);
    ctx.launcher = launcher;
    std::fs::create_dir_all(ctx.repo.join("src")).unwrap();
    std::fs::write(ctx.repo.join("src/a.rs"), "broken").unwrap();
    git.set_tree_id(&ctx.repo, "tree-1");

    let gate = ChecksGate { checks };
    let tree = GateTree {
        tree: "tree-01".parse().unwrap(),
        path: ctx.repo.clone(),
    };
    let gated = gate.run(&ctx, &tree, &land_options(), None, &Excused::new());

    assert!(!gated.run.passed(), "{gated:?}");
    let mut failed: Vec<&str> = gated
        .run
        .failures
        .iter()
        .map(|f| f.check.as_str())
        .collect();
    failed.sort_unstable();
    assert_eq!(failed, ["lint:b", "style:a"], "{gated:?}");
    assert!(
        builds.requests().is_empty(),
        "no build should start when cheap pre-pass checks fail: {:?}",
        builds.requests()
    );
    assert!(
        gated.run.unlisted.iter().any(|name| name == "unit"),
        "{gated:?}"
    );
}

#[test]
fn a_failing_early_check_refuses_a_retry_before_heavy_builds_and_includes_cheap_prepass() {
    let (mut ctx, checks, git, hub, builds) = crate::checks::tests::tip_test_world(
        manifest_with_fast_and_early(),
        &["src/a.rs"],
        LISTING,
    );
    ctx.config.land.recheck_failures_first = true;
    hub.set_open_regressions(Vec::new());
    let launcher = Scripted::new(
        ctx.repo.join("out"),
        LISTING,
        &["style:a", "lint:b", "unit:c"],
    );
    ctx.launcher = launcher.clone();
    std::fs::create_dir_all(ctx.repo.join("src")).unwrap();
    std::fs::write(ctx.repo.join("src/a.rs"), "still broken").unwrap();
    git.set_tree_id(&ctx.repo, "tree-2");

    let world = world();
    let db = Arc::new(Mutex::new(ignite_store::local::open_in_memory().unwrap()));
    {
        let conn = db.lock().unwrap();
        land_refusals::record(&conn, "t.1", "unit:c", &"a".repeat(40), 0).unwrap();
    }
    let gate = Arc::new(ChecksGate { checks });
    let clock = world.clock.clone();
    let landing = Landing {
        trees: world.trees.clone(),
        gate,
        records: Records::new(&world.records),
        express: None,
        format: None,
        pause: Arc::new(move |seconds| clock.advance(seconds)),
        emergency_db: Some(db),
    };
    let tree = GateTree {
        tree: "tree-01".parse().unwrap(),
        path: ctx.repo.clone(),
    };
    let head = "b".repeat(40).parse().unwrap();
    let refused = landing
        .recheck_first(&ctx, &tree, &head, &land_options(), &Excused::new())
        .expect("recheck should refuse on early failure");

    let mut failed: Vec<&str> = refused
        .run
        .failures
        .iter()
        .map(|f| f.check.as_str())
        .collect();
    failed.sort_unstable();
    assert_eq!(failed, ["lint:b", "style:a"], "{refused:?}");
    assert!(
        !launcher.ran_check("unit:c"),
        "heavy check must not run when an early check fails"
    );
    assert!(
        builds.requests().is_empty(),
        "heavy product must not build when an early check fails: {:?}",
        builds.requests()
    );
}

#[test]
fn a_retry_with_passing_early_and_recheck_skips_the_extra_non_early_prepass() {
    let (mut ctx, checks, git, hub, builds) = crate::checks::tests::tip_test_world(
        manifest_with_fast_and_early(),
        &["src/a.rs"],
        LISTING,
    );
    ctx.config.land.recheck_failures_first = true;
    hub.set_open_regressions(Vec::new());
    let launcher = Scripted::new(ctx.repo.join("out"), LISTING, &["style:a"]);
    ctx.launcher = launcher.clone();
    std::fs::create_dir_all(ctx.repo.join("src")).unwrap();
    std::fs::write(ctx.repo.join("src/a.rs"), "fixed").unwrap();
    git.set_tree_id(&ctx.repo, "tree-2");
    builds.ensure(&"tree-01".parse().unwrap(), "deps", &[]);

    let world = world();
    let db = Arc::new(Mutex::new(ignite_store::local::open_in_memory().unwrap()));
    {
        let conn = db.lock().unwrap();
        land_refusals::record(&conn, "t.1", "unit:c", &"a".repeat(40), 0).unwrap();
    }
    let gate = Arc::new(ChecksGate { checks });
    let clock = world.clock.clone();
    let landing = Landing {
        trees: world.trees.clone(),
        gate,
        records: Records::new(&world.records),
        express: None,
        format: None,
        pause: Arc::new(move |seconds| clock.advance(seconds)),
        emergency_db: Some(db),
    };
    let tree = GateTree {
        tree: "tree-01".parse().unwrap(),
        path: ctx.repo.clone(),
    };
    let head = "b".repeat(40).parse().unwrap();
    assert!(
        landing
            .recheck_first(&ctx, &tree, &head, &land_options(), &Excused::new())
            .is_none(),
        "a passing early pass and recheck must hand straight off to the full gate"
    );
    assert!(
        launcher.ran_check("lint:b"),
        "early check must run before the recheck"
    );
    assert!(
        !launcher.ran_check("style:a"),
        "passing recheck must not run extra non-early cheap checks"
    );
}

#[test]
fn a_retry_reports_all_early_source_and_build_lint_failures_before_heavy_builds() {
    let manifest = "\
        [product.deps]\nbuild = \"make deps\"\ninputs = [\"src\"]\noutputs = [\"deps\"]\n\
        [product.lint-bin]\nbuild = \"make lint\"\ninputs = [\"src\"]\noutputs = [\"lint-bin\"]\n\
        [family.source]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
        always = true\nearly = true\ninputs = [\"src\"]\nlist = \"lister\"\nrun = \"runner {checks}\"\n\
        [family.clippy]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
        always = true\nearly = true\nbuilds = true\nneeds = [\"lint-bin\"]\n\
        inputs = [\"src\"]\nlist = \"lister\"\nrun = \"runner {checks}\"\n\
        [family.rust-tests]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
        always = true\nneeds = [\"deps\"]\ninputs = [\"src\"]\nlist = \"lister\"\nrun = \"runner {checks}\"\n";
    let listing =
        "{\"check\":\"source:a\"}\n{\"check\":\"clippy:b\"}\n{\"check\":\"rust-tests:c\"}\n";
    let (mut ctx, checks, git, hub, builds) =
        crate::checks::tests::tip_test_world(manifest, &["src/a.rs"], listing);
    ctx.config.land.recheck_failures_first = true;
    hub.set_open_regressions(Vec::new());
    let launcher = Scripted::new(
        ctx.repo.join("out"),
        listing,
        &["source:a", "clippy:b", "rust-tests:c"],
    );
    ctx.launcher = launcher.clone();
    std::fs::create_dir_all(ctx.repo.join("src")).unwrap();
    std::fs::write(ctx.repo.join("src/a.rs"), "broken").unwrap();
    git.set_tree_id(&ctx.repo, "tree-2");

    let world = world();
    let db = Arc::new(Mutex::new(ignite_store::local::open_in_memory().unwrap()));
    {
        let conn = db.lock().unwrap();
        land_refusals::record(&conn, "t.1", "rust-tests:c", &"a".repeat(40), 0).unwrap();
    }
    let gate = Arc::new(ChecksGate { checks });
    let clock = world.clock.clone();
    let landing = Landing {
        trees: world.trees.clone(),
        gate,
        records: Records::new(&world.records),
        express: None,
        format: None,
        pause: Arc::new(move |seconds| clock.advance(seconds)),
        emergency_db: Some(db),
    };
    let tree = GateTree {
        tree: "tree-01".parse().unwrap(),
        path: ctx.repo.clone(),
    };
    let head = "b".repeat(40).parse().unwrap();
    let refused = landing
        .recheck_first(&ctx, &tree, &head, &land_options(), &Excused::new())
        .expect("recheck should fail fast on early source and clippy failures");

    let mut failed: Vec<&str> = refused
        .run
        .failures
        .iter()
        .map(|f| f.check.as_str())
        .collect();
    failed.sort_unstable();
    assert_eq!(failed, ["clippy:b", "source:a"], "{refused:?}");
    assert!(
        !launcher.ran_check("rust-tests:c"),
        "heavy test check must not run when early checks fail"
    );
    let built = builds.requests();
    assert!(
        !built.iter().any(|(_, product, _)| product == "deps"),
        "heavy test-binary build must not start when early checks fail: {built:?}"
    );
}

/// On December 30, 2026 a landing that had been refused once for a lint was run again with code
/// that did not compile. The early pass of the retry kept the failure of each lint, but neither
/// its outcome nor the failed build, so the gate said "all passed" and the landing pushed.
#[test]
fn a_retry_whose_lint_build_fails_has_not_passed() {
    let manifest = "\
        [product.lint-bin]\nbuild = \"make lint\"\ninputs = [\"src\"]\noutputs = [\"lint-bin\"]\n\
        [family.clippy]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
        always = true\nearly = true\nbuilds = true\nneeds = [\"lint-bin\"]\nlist_needs = []\n\
        inputs = [\"src\"]\nlist = \"lister\"\nrun = \"runner {checks}\"\n";
    let listing = "{\"check\":\"clippy:b\"}\n";
    let (mut ctx, checks, git, hub, builds) =
        crate::checks::tests::tip_test_world(manifest, &["src/a.rs"], listing);
    ctx.config.land.recheck_failures_first = true;
    hub.set_open_regressions(Vec::new());
    ctx.launcher = Scripted::new(ctx.repo.join("out"), listing, &[]);
    std::fs::create_dir_all(ctx.repo.join("src")).unwrap();
    std::fs::write(ctx.repo.join("src/a.rs"), "broken").unwrap();
    git.set_tree_id(&ctx.repo, "tree-2");
    let log = ctx.repo.join("build.log");
    std::fs::write(&log, "error[E0425]: cannot find value `x`\n").unwrap();
    let failed = BuildResult::Failed {
        output: log,
        usage: Usage::default(),
    };
    let tree = GateTree {
        tree: "tree-01".parse().unwrap(),
        path: ctx.repo.clone(),
    };
    builds.script(&tree.tree, "lint-bin", failed);

    let world = world();
    let db = ignite_store::local::open_in_memory().unwrap();
    land_refusals::record(&db, "t.1", "clippy:b", &"a".repeat(40), 0).unwrap();
    let clock = world.clock.clone();
    let landing = Landing {
        trees: world.trees.clone(),
        gate: Arc::new(ChecksGate { checks }),
        records: Records::new(&world.records),
        express: None,
        format: None,
        pause: Arc::new(move |seconds| clock.advance(seconds)),
        emergency_db: Some(Arc::new(Mutex::new(db))),
    };
    let none = Excused::new();

    let early = (landing.gate).recheck_early_prepass(&ctx, &tree, &land_options(), &[], &none);
    assert!(!early.passed(), "{early:?}");
    assert_eq!(early.build_failures.len(), 1, "{early:?}");
    let gated = GateRun {
        run: early,
        ..GateRun::default()
    };
    let said = format!("{:?}", crate::checks::verbs::gate_lines(&gated));
    assert!(said.contains("INCOMPLETE"), "{said}");
    assert!(!said.contains("all passed"), "{said}");

    let head = "b".repeat(40).parse().unwrap();
    let refused = landing.recheck_first(&ctx, &tree, &head, &land_options(), &none);
    assert!(refused.is_some_and(|gated| !gated.run.passed()));
}
