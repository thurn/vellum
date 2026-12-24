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
    let verdicts =
        gate.run_checks_and_families(&world.ctx, &tree, &named, &whole, None, &options);
    assert_eq!(verdicts.len(), 2, "{verdicts:?}");
    assert_eq!(world.launcher.commands("lister"), [vec!["lister"]]);
}

/// A name outside the family's groups may be new, so the whole family is searched for it.
#[test]
fn a_check_in_no_known_group_is_looked_for_in_the_whole_listing() {
    let (world, _) = super::named::grouped();
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:green/play/a"}"#.into();
    let verdicts = recheck(&world, "unit:green/play/a");
    assert_eq!(verdicts[0].outcome, Outcome::Pass);
    assert_eq!(world.launcher.commands("lister"), [vec!["lister"]]);
}
