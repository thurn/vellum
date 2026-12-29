//! What the landing's replay recheck (`LandGate::run_checks`) reports for a check that could
//! not run. A landing refused with "the replay check did not complete" and no output once left
//! its worker nothing to fix, so the reason must reach the refusal. Also which checks it lists to
//! find the ones it runs.

use super::*;
use crate::land::env::{ChecksGate, GateTree, LandGate};

fn recheck(world: &World, check: &str) -> Vec<crate::land::env::CheckVerdict> {
    let gate = ChecksGate {
        checks: world.checks.clone(),
    };
    let tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    gate.run_checks(&world.ctx, &tree, &[name(check)], &options(false))
}

#[test]
fn a_tree_that_cannot_be_read_gives_each_check_the_reason() {
    let world = jsonl_world();
    fs::create_dir_all(world.dir.join("checks")).unwrap();
    fs::write(world.dir.join("checks/broken.toml"), "[family.unit\n").unwrap();
    let verdicts = recheck(&world, "unit:a");
    assert_eq!(verdicts.len(), 1, "{verdicts:?}");
    assert_eq!(verdicts[0].outcome, Outcome::Incomplete);
    assert!(
        verdicts[0].output.contains("could not be read"),
        "{}",
        verdicts[0].output
    );
}

#[test]
fn a_family_whose_listing_fails_gives_its_checks_the_reason() {
    let world = jsonl_world();
    *world.launcher.list_exit.lock().unwrap() = 1;
    let verdicts = recheck(&world, "unit:a");
    assert_eq!(verdicts.len(), 1, "{verdicts:?}");
    assert_eq!(verdicts[0].outcome, Outcome::Incomplete);
    assert!(
        verdicts[0]
            .output
            .contains("listing the unit checks failed"),
        "{}",
        verdicts[0].output
    );
}

/// Listing the family whole played every recording of a game's client to run one check of it.
#[test]
fn a_check_run_by_name_lists_only_its_group() {
    let (world, _) = super::named::grouped();
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:red/play/a","digest":"1"}
{"check":"unit:red/play/b","digest":"2"}"#
        .into();
    let verdicts = recheck(&world, "unit:red/play/a");
    assert_eq!(verdicts.len(), 1, "{verdicts:?}");
    assert_eq!(verdicts[0].check, name("unit:red/play/a"));
    assert_eq!(verdicts[0].outcome, Outcome::Pass);
    assert_eq!(world.launcher.commands("lister"), [vec!["lister", "red"]]);
    // Part of a family does not stand for its inventory.
    assert!(world.checks.latest_listing("unit").is_none());
    assert!(world.hub.listing_keys().is_empty());
}

/// A family rechecked as a whole needs its whole listing, also when one of its checks is named.
#[test]
fn a_whole_family_is_listed_whole_beside_a_check_run_by_name() {
    let (world, _) = super::named::grouped();
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:red/play/a"}
{"check":"unit:blue/play/c"}"#
        .into();
    let gate = ChecksGate {
        checks: world.checks.clone(),
    };
    let tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    let named = [name("unit:red/play/a")];
    let whole = ["unit".to_owned()];
    let options = options(false);
    let verdicts = gate.run_checks_and_families(&world.ctx, &tree, &named, &whole, None, &options);
    assert_eq!(verdicts.len(), 2, "{verdicts:?}");
    assert_eq!(world.launcher.commands("lister"), [vec!["lister"]]);
}

/// A landing compares the scenarios of a card it adds with `staging`, which has no such card.
/// Looking for them listed the whole family there, after building the program the listing runs.
#[test]
fn a_check_in_no_group_of_the_tree_is_absent_and_nothing_is_listed() {
    let (world, _) = super::named::grouped();
    let verdicts = recheck(&world, "unit:green/play/a");
    assert_eq!(verdicts.len(), 1, "{verdicts:?}");
    assert!(verdicts[0].absent, "{verdicts:?}");
    assert!(world.launcher.commands("lister").is_empty());
}

#[test]
fn beside_an_absent_check_only_the_others_groups_are_listed_and_run() {
    let (world, _) = super::named::grouped();
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:red/play/a"}"#.into();
    let gate = ChecksGate {
        checks: world.checks.clone(),
    };
    let tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    // The group exists for the second name, so only its listing can say the check does not.
    let named = [
        name("unit:green/play/a"),
        name("unit:red/play/new"),
        name("unit:red/play/a"),
    ];
    let verdicts = gate.run_checks(&world.ctx, &tree, &named, &options(false));
    let found = |check: &str| {
        let verdict = verdicts.iter().find(|v| v.check == name(check)).unwrap();
        (verdict.absent, verdict.outcome)
    };
    assert_eq!(found("unit:red/play/a"), (false, Outcome::Pass));
    assert_eq!(found("unit:red/play/new"), (true, Outcome::Incomplete));
    assert_eq!(found("unit:green/play/a"), (true, Outcome::Incomplete));
    assert_eq!(world.launcher.commands("lister"), [vec!["lister", "red"]]);
}

/// A family whose listing needs a build can still name its checks without one.
#[test]
fn a_check_the_names_listing_lacks_is_absent() {
    let world = world(
        r#"
[family.unit]
kind = "regression"
adapter = "jsonl"
platforms = "any"
inputs = ["src"]
digest_inputs = ["src"]
list = "lister"
list_names = "lister names"
run = "runner {checks}"
"#,
        &[],
        FakeHistory::default(),
    );
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:set/old"}"#.into();
    let verdicts = recheck(&world, "unit:set/new");
    assert!(verdicts[0].absent, "{verdicts:?}");
    assert_eq!(world.launcher.commands("lister"), [vec!["lister", "names"]]);

    // A listing with a refused line may have lost the name, so nothing is taken as absent.
    *world.launcher.listing.lock().unwrap() =
        "{\"check\":\"unit:set/old\"}\n{\"check\":\"unit:set/new\",\"inputs\":1}".into();
    let verdicts = recheck(&world, "unit:set/new");
    assert!(!verdicts.iter().any(|v| v.absent), "{verdicts:?}");
}

/// Runs the named checks of the `rs` family on a replay that also changed the `cards` package.
fn recheck_packages(named: &[CheckName]) -> (Vec<Outcome>, Vec<Vec<String>>, usize) {
    use super::package_listings::{gate_listing, list_commands, workspace_world, write_workspace};
    let (world, checks) = workspace_world();
    gate_listing(&world, &checks);
    let (listed, built) = (list_commands(&world).len(), world.builds.requests().len());
    write_workspace(
        &world,
        "//! The cards.\npub fn exile() { let _ = 1; }\n",
        'd',
    );
    *world.launcher.nextest_run.lock().unwrap() =
        "{\"type\":\"test\",\"event\":\"ok\",\"name\":\"core::core$a\"}\n\
         {\"type\":\"test\",\"event\":\"ok\",\"name\":\"cards::cards$b\"}\n"
            .to_owned();
    let gate = ChecksGate { checks };
    let tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    let replay = RunOptions {
        verb: "replay".to_owned(),
        ..options(false)
    };
    let verdicts = gate.run_checks(&world.ctx, &tree, named, &replay);
    let requests = world.builds.requests();
    (
        verdicts.iter().map(|v| v.outcome).collect(),
        requests[built..].iter().map(|r| r.2.clone()).collect(),
        list_commands(&world).len() - listed,
    )
}

/// The recheck of a landing listed every package whose test names could have changed to find one
/// test, so it built the tests of the whole workspace on each pass.
#[test]
fn a_test_run_by_name_builds_only_its_own_package() {
    let (outcomes, built, listed) = recheck_packages(&[name("rs:core::a")]);
    assert_eq!(outcomes, [Outcome::Pass]);
    assert_eq!(built, [["core"]], "the changed cards package is not built");
    assert_eq!(
        listed, 0,
        "the core package's test names cannot have changed"
    );

    let (outcomes, built, listed) = recheck_packages(&[name("rs:cards::b")]);
    assert_eq!(outcomes, [Outcome::Pass]);
    assert!(built.iter().all(|p| p == &["cards"]), "{built:?}");
    assert_eq!(listed, 1);
}

/// A check absent from the newest listing scopes to its `<package>::` prefix when the tree has
/// that package, and falls back to every changed package when its prefix names no package in the
/// tree.
#[test]
fn a_test_in_no_listing_is_looked_for_in_every_changed_package() {
    let (outcomes, built, _) = recheck_packages(&[name("rs:core::a"), name("rs:core::new")]);
    assert_eq!(outcomes, [Outcome::Pass, Outcome::Incomplete]);
    assert_eq!(built, [["core"]], "the changed cards package is not built");

    let (outcomes, built, _) = recheck_packages(&[name("rs:core::a"), name("rs:missing::new")]);
    assert_eq!(outcomes, [Outcome::Pass, Outcome::Incomplete]);
    assert!(built.contains(&vec!["cards".to_owned()]), "{built:?}");
}
