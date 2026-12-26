//! The streaming gate runs one family at a time, even when their test builds can be shared.

use std::slice::from_ref;

use super::*;
use crate::checks::{
    gate::{Item, pricing::Prices},
    plan::GateCatches,
    scope::GateChanges,
};

type FamilyItems = (String, Vec<Item>);

fn list(checks: &Checks, ctx: &Context, tree: &OpenTree, options: &RunOptions) -> Vec<FamilyItems> {
    let scopes = BTreeMap::from([
        ("core-tests".to_owned(), vec!["core".to_owned()]),
        ("cards-tests".to_owned(), vec!["cards".to_owned()]),
    ]);
    let mut run = CheckRun::default();
    let prepared = checks.prepare_scoped(
        ctx,
        tree,
        &["core-tests", "cards-tests"],
        &scopes,
        options,
        &mut run,
    );
    assert_eq!(prepared.len(), 2, "{run:?}");
    prepared
        .into_iter()
        .map(|family| {
            (
                family.family,
                family.keyed.into_iter().map(|item| (item, None)).collect(),
            )
        })
        .collect()
}

#[test]
fn mixed_gate_builds_only_the_selected_packages_once() {
    let (world, mut ctx, checks, builds, compiler) = disjoint_world();
    ctx.config.gate.zero_extra_builds = true;
    ctx.config.gate.stream_fail_fast = true;
    let options = RunOptions {
        class: Class::Land,
        verb: "land".into(),
        stage: RunStage::Gate,
        ..options(false)
    };
    let tree = checks
        .open(&ctx, &TreeId::new("tree-01").unwrap())
        .unwrap()
        .1;
    let prices = |paths: &[String]| {
        let mut changes = GateChanges::default();
        changes.paths = paths;
        Prices::new(
            &checks,
            &ctx,
            &tree,
            &checks.families().collect::<Vec<_>>(),
            &changes,
            &GateCatches::read(&checks, &ctx, &tree, paths, None),
            &options,
        )
        .unwrap()
    };
    let paths = [
        "game/cards/src/lib.rs".to_owned(),
        "game/core/src/lib.rs".to_owned(),
    ];
    let both = prices(&paths);
    let run = |prices: &Prices, families: &[FamilyItems]| {
        let mut run = CheckRun::default();
        checks.run_families(&prices.ctx, &tree, families.to_vec(), &options, &mut run);
        run.outcomes
    };
    let trace = || std::mem::take(&mut *compiler.builds.lock().unwrap());
    let combined = vec!["cargo", "test", "--no-run", "-p", "cards", "-p", "core"];
    let cards = vec!["cargo", "test", "--no-run", "-p", "cards"];
    let core = vec!["cargo", "test", "--no-run", "-p", "core"];
    // Offering one family at a time reproduces the gate before it shared
    // requests. Start both comparisons without any held binaries.
    let separate = |families: &[FamilyItems]| {
        builds.forget(&tree.id);
        let outcomes: Vec<_> = families
            .iter()
            .flat_map(|family| run(&both, from_ref(family)))
            .collect();
        assert_eq!(trace(), [cards.clone(), core.clone()]);
        builds.forget(&tree.id);
        outcomes
    };
    let passed = [
        (name("cards-tests:cards::b1"), Outcome::Pass),
        (name("core-tests:core::a1"), Outcome::Pass),
    ];

    // Listing covers execution. A new lease with the same listing but no
    // held products needs the same single build at execution instead.
    let families = list(&checks, &both.ctx, &tree, &options);
    assert_eq!(trace(), from_ref(&combined));
    assert_eq!(run(&both, &families), passed);
    assert!(trace().is_empty());
    let baseline = separate(&families);
    assert_eq!(baseline, passed);
    assert_eq!(run(&both, &families), baseline);
    assert_eq!(trace(), from_ref(&combined));

    // Only the changed package needs rebuilding. Re-list to key the same
    // checks at their new inputs.
    change_file(&world, &paths[0], "game/cards", CARDS_CODE, 'c');
    let families = list(&checks, &both.ctx, &tree, &options);
    assert_eq!(run(&both, &families), passed);
    assert_eq!(trace(), from_ref(&cards));

    // The first permitted build cannot prepare a second, unapproved package.
    builds.forget(&tree.id);
    let incomplete = [
        passed[0].clone(),
        (passed[1].0.clone(), Outcome::Incomplete),
    ];
    assert_eq!(run(&prices(&paths[..1]), &families), incomplete);
    assert_eq!(trace(), from_ref(&cards));

    // A failed union costs one attempt plus the two separate builds needed
    // to attribute the failure. The first family can still pass.
    compiler.fail_packages.lock().unwrap().push("core".into());
    let baseline = separate(&families);
    assert_eq!(baseline, incomplete);
    assert_eq!(run(&both, &families), baseline);
    assert_eq!(trace(), [combined, cards, core]);
}

/// On December 26, 2026, a landing built the scenario runner for its change, then for its base
/// in the same tree to compare a failed check, and then again for the unchanged change.
#[test]
fn a_change_checked_again_after_its_base_reuses_its_programs() {
    let gates = super::programs::Gates::new(&super::programs::manifest());
    let cards = |text: &str, version| {
        change_file(
            &gates.world,
            "game/cards/src/lib.rs",
            "game/cards",
            text,
            version,
        );
    };
    let core = |text: &str, version| {
        change_file(
            &gates.world,
            "game/core/src/lib.rs",
            "game/core",
            text,
            version,
        );
    };
    let (old_core, new_core) = ("pub fn core() {}\n", "pub fn core() { let _ = 2; }\n");

    // The change edits a card. Its base has the old card and a different library.
    cards(CARDS_CODE, 'c');
    assert_eq!(gates.run(CARDS_CODE), 1);
    cards(CARDS_V1, 'b');
    core(new_core, 'd');
    assert_eq!(gates.run(CARDS_V1), 1);
    cards(CARDS_CODE, 'c');
    core(old_core, 'a');
    assert_eq!(gates.run(CARDS_CODE), 0);

    // The same card on the changed library is a different input, and so is another card edit.
    core(new_core, 'd');
    assert_eq!(gates.run(CARDS_CODE), 1);
    let edited = "//! The cards.\npub fn exile() { let _ = 3; }\n";
    cards(edited, 'e');
    assert_eq!(gates.run(edited), 1);
}
