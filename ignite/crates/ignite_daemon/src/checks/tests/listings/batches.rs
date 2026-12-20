//! A train builds two selected subsets together but runs and reports each batch separately.

use std::sync::atomic::AtomicBool;

use super::*;
use crate::checks::tests::staged_builds::{self, DisjointLauncher};
use ignite_core::traits::Reserve;

const PACKAGES: &str = r#"
[product.tests]
compiles = true
dir = "game"
build = "cargo test --no-run {packages}"
inputs = ["crate-closure"]
outputs = ["target"]

[family.rs]
kind = "regression"
adapter = "nextest"
platforms = ["macos"]
needs = ["tests"]
list_needs = []
list = "cargo nextest list {packages} --message-format json"
run = "cargo nextest run {packages} --message-format libtest-json-plus"
inputs = ["crate-closure"]
"#;

fn setup() -> (World, Context, Arc<Checks>, Arc<DisjointLauncher>) {
    let (world, mut ctx, checks, _, compiler) = staged_builds::workspace(PACKAGES);
    ctx.launcher = world.launcher.clone();
    ctx.config.candidate.enabled = true;
    ctx.config.train.enabled = true;
    ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Macos);
    let mut suites = Vec::new();
    for pkg in ["core", "cards"] {
        suites.push(format!(
            r#""{pkg}": {{"binary-id":"{pkg}","binary-name":"{pkg}","package-name":"{pkg}","testcases":{{"a":{{"ignored":false,"filter-match":{{"status":"matches"}}}}}}}}"#
        ));
        writeln!(
            world.launcher.nextest_run.lock().unwrap(),
            r#"{{"type":"test","event":"ok","name":"{pkg}::{pkg}$a"}}"#
        )
        .unwrap();
    }
    *world.launcher.listing.lock().unwrap() =
        format!(r#"{{"rust-suites":{{{}}}}}"#, suites.join(","));
    (world, ctx, checks, compiler)
}

pub(crate) fn nextest_batches() -> (Context, Arc<Checks>, impl Fn() -> usize) {
    let (_, ctx, checks, compiler) = setup();
    (ctx, checks, move || compiler.builds.lock().unwrap().len())
}

pub(crate) fn nextest_overlapping_batches() -> (Context, Arc<Checks>, impl Fn() -> Vec<Vec<String>>)
{
    let packages = ["core", "cards", "rules", "ui"];
    let (world, mut ctx, checks, _, compiler) =
        staged_builds::workspace_with_packages(PACKAGES, &packages);
    ctx.launcher = world.launcher.clone();
    ctx.config.candidate.enabled = true;
    ctx.config.train.enabled = true;
    ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Macos);
    let mut suites = Vec::new();
    for pkg in packages {
        let mut cases = Vec::new();
        for tc in ["a", "b", "c"] {
            cases.push(format!(
                r#""{tc}":{{"ignored":false,"filter-match":{{"status":"matches"}}}}"#
            ));
            writeln!(
                world.launcher.nextest_run.lock().unwrap(),
                r#"{{"type":"test","event":"ok","name":"{pkg}::{pkg}${tc}"}}"#
            )
            .unwrap();
        }
        suites.push(format!(
            r#""{pkg}": {{"binary-id":"{pkg}","binary-name":"{pkg}","package-name":"{pkg}","testcases":{{{}}}}}"#,
            cases.join(",")
        ));
    }
    *world.launcher.listing.lock().unwrap() =
        format!(r#"{{"rust-suites":{{{}}}}}"#, suites.join(","));
    (ctx, checks, move || compiler.builds.lock().unwrap().clone())
}

#[derive(Default, Debug, Eq, PartialEq)]
struct Results {
    commands: Vec<Vec<String>>,
    outcomes: Vec<(CheckName, Outcome)>,
    cached: u32,
    reports: Vec<Vec<CheckName>>,
}

#[derive(Clone, Copy)]
enum Case {
    Success,
    Cached,
    Broken,
    Refused,
    StopAfterFirst,
    StopBeforeBuild,
}

fn verify(pair: bool, case: Case) -> (Vec<Vec<String>>, Results) {
    let (world, ctx, checks, compiler) = setup();
    let tree = TreeId::new("tree-01").unwrap();
    let tip = RunOptions {
        verb: "tip".into(),
        stage: RunStage::TipBefore,
        class: Class::Tip,
        reserve: Some(Reserve::TipRound),
        ..options(false)
    };
    let batches = [
        (3, vec![name("rs:core::a")]),
        (8, vec![name("rs:cards::a")]),
    ];
    if matches!(case, Case::Cached) {
        // Another tree supplied the result, so this tree still has neither product.
        assert!(checks.run(&world.ctx, &tree, &batches[1].1, &tip).passed());
        world.launcher.runs.lock().unwrap().clear();
    }
    if matches!(case, Case::Broken) {
        *compiler.fail_packages.lock().unwrap() = vec!["cards".into()];
    }
    let stop = AtomicBool::new(false);
    let reports = Mutex::new(Vec::new());
    let granted = |batch| batch != 8 || !matches!(case, Case::Refused);
    let claim_pair = |current, next| {
        assert_eq!((current, next), (3, 8));
        granted(next)
    };
    let callbacks = BatchCallbacks {
        claim: &|batch| {
            if matches!(case, Case::StopBeforeBuild) {
                stop.store(true, Ordering::SeqCst);
            }
            granted(batch)
        },
        pair: pair.then_some(&claim_pair),
        failed: &|keys| assert!(keys.is_empty()),
        passed: &|hits| {
            reports
                .lock()
                .unwrap()
                .push(hits.iter().map(|(k, _)| k.clone()).collect());
            if matches!(case, Case::StopAfterFirst) {
                stop.store(true, Ordering::SeqCst);
            }
        },
        stop: Some(&stop),
    };
    let (run, _) = checks.run_batches(&ctx, &tree, "rs", &batches, &tip, &callbacks);
    let commands = world
        .launcher
        .commands("cargo")
        .into_iter()
        .filter(|args| args[2] == "run")
        .collect();
    let builds = compiler.builds.lock().unwrap().clone();
    (
        builds,
        Results {
            commands,
            outcomes: run.outcomes,
            cached: run.from_cache,
            reports: reports.into_inner().unwrap(),
        },
    )
}

#[test]
fn claimed_nextest_batches_share_one_build_and_keep_both_test_selections() {
    let (before, expected) = verify(false, Case::Success);
    let (after, actual) = verify(true, Case::Success);
    assert_eq!(actual, expected);
    assert_eq!(before.len(), 2, "{before:?}");
    assert_eq!(
        after,
        [vec![
            "cargo", "test", "--no-run", "-p", "cards", "-p", "core"
        ]]
    );
    assert_eq!(actual.commands.len(), 2);
    for (i, package) in ["core", "cards"].iter().enumerate() {
        let check = name(&format!("rs:{package}::a"));
        assert_eq!(&actual.commands[i][3..5], &["-p", package]);
        assert_eq!(actual.reports[i], std::slice::from_ref(&check));
        assert_eq!(actual.outcomes[i], (check, Outcome::Pass));
    }
}

#[test]
fn a_failed_combined_build_only_blocks_the_broken_batch() {
    let (_, expected) = verify(false, Case::Broken);
    let (builds, actual) = verify(true, Case::Broken);
    assert_eq!(actual, expected);
    assert_eq!(builds.len(), 3, "{builds:?}");
    assert_eq!(
        actual.outcomes,
        [
            (name("rs:core::a"), Outcome::Pass),
            (name("rs:cards::a"), Outcome::Incomplete),
        ]
    );
}

#[test]
fn cached_refused_and_cancelled_batches_do_not_start_new_work() {
    for case in [
        Case::Cached,
        Case::Refused,
        Case::StopBeforeBuild,
        Case::StopAfterFirst,
    ] {
        let (_, expected) = verify(false, case);
        let (builds, actual) = verify(true, case);
        assert_eq!(actual, expected);
        if matches!(case, Case::StopBeforeBuild) {
            assert!(builds.is_empty());
            assert!(actual.commands.is_empty());
        } else {
            assert_eq!(actual.commands.len(), 1);
            assert_eq!(builds.len(), 1);
            if !matches!(case, Case::StopAfterFirst) {
                assert_eq!(&builds[0][3..], &["-p", "core"]);
            }
        }
        if matches!(case, Case::Cached) {
            assert_eq!(actual.cached, 1);
        }
    }
}
