use super::*;
use ignite_core::protocol::hub::OpenRegression;
use ignite_core::traits::Builds;

#[test]
fn displacement_includes_an_unlisted_catch_without_building_a_stale_product() {
    let mut world = recent_catch_world();
    world.ctx.config.gate.zero_extra_builds = true;
    let tree = TreeId::new("tree-01").unwrap();
    let gated = world.checks.gate(&world.ctx, &tree, &options(false));
    assert!(gated.run.passed(), "{gated:?}");
    assert_eq!(gated.displaced_catches, [name("unit:recent")]);
    assert!(world.builds.requests().is_empty());
    assert!(world.launcher.commands("lister").is_empty());
    let text = verbs::render(&verbs::gate_lines(&gated));
    assert!(text.contains("unit:recent"), "{text}");
    assert!(text.contains("products deps"), "{text}");
}

/// The gate asks whether the named catch is off. It must not read the family's whole record,
/// which this hub refuses: for a family of 340,000 checks that took longer than the rest of
/// the gate.
#[test]
fn displacement_excludes_switched_off_catches_in_a_deferred_family() {
    let history = FakeHistory {
        fail_stats: ["unit".to_owned()].into(),
        ..FakeHistory::default()
    };
    let mut world = recent_catch_world_with(CheckState::Off, history);
    world.ctx.config.gate.zero_extra_builds = true;
    let tree = TreeId::new("tree-01").unwrap();
    let gated = world.checks.gate(&world.ctx, &tree, &options(false));
    assert!(gated.run.passed(), "{gated:?}");
    assert_eq!(gated.run.cold_families, ["unit"]);
    assert!(gated.displaced_catches.is_empty(), "{gated:?}");
    assert!(world.builds.requests().is_empty());
}

#[test]
fn displacement_excludes_catches_absent_from_a_full_listing() {
    let mut world = recent_catch_world();
    let tree = use_listing_without_recent_catch(&mut world);
    let gated = world.checks.gate(&world.ctx, &tree, &options(false));
    assert!(gated.run.passed(), "{gated:?}");
    assert_eq!(
        gated.run.authoritative_listings["unit"],
        [name("unit:other")].into()
    );
    assert!(gated.displaced_catches.is_empty(), "{gated:?}");
}

fn use_listing_without_recent_catch(world: &mut World) -> TreeId {
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.gate.seconds = 0.0;
    world.ctx.config.gate.total_cpu_minutes = 0;
    let tree = TreeId::new("tree-01").unwrap();
    world.builds.ensure(&tree, "deps", &[]);
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:other"}"#.to_owned();
    tree
}

/// Every landing in the area of a benchmark's last catch named the benchmark as displaced, so
/// each release train ran it, though its family runs only after `master` moves.
#[test]
fn displacement_excludes_catches_of_a_family_that_runs_after_master_moves() {
    let mut world = recent_catch_world_declaring(
        "stage = \"nightly\"\nlegacy_stage = \"after-master\"\ncpu_minutes = 1.0\n\
         compiles_in_adapter = true\n",
        CheckState::On,
        FakeHistory::default(),
    );
    world.ctx.config.gate.zero_extra_builds = true;
    let tree = TreeId::new("tree-01").unwrap();
    // With family shares on, the stage is resolved from `stage`, and otherwise from
    // `legacy_stage`.
    for shares in [false, true] {
        world.ctx.config.candidate.enabled = shares;
        world.ctx.config.gate.family_shares = shares;
        let gated = world.checks.gate(&world.ctx, &tree, &options(false));
        assert!(gated.run.passed(), "{gated:?}");
        assert!(gated.displaced_catches.is_empty(), "{shares}: {gated:?}");
        assert!(world.launcher.commands("runner").is_empty());
    }
}

/// On January 1, 2027 release train 79 stayed in `verifying` for over half an hour after all its
/// checks had passed. A landing in the train had retired one of its witnesses, and each round
/// forgot that check instead of reporting it dropped, so the hub asked for it again.
#[test]
fn a_train_reports_a_retired_witness_that_its_listing_no_longer_names() {
    let witnesses = [name("unit:retired"), name("unit:sample")].into();
    let mut world = world(MANIFEST, &["src/a.py"], FakeHistory::default());
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.train.enabled = true;
    world.ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Macos);
    let retiring = |check: &str| OpenRegression {
        check: name(check),
        ticket: TicketId::new("tk.1").unwrap(),
        off: true,
        retiring: true,
    };
    world
        .hub
        .set_open_regressions(vec![retiring("unit:retired"), retiring("unit:other")]);
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:sample"}"#.into();
    let listed = world
        .checks
        .regression_with_witnesses(
            &world.ctx,
            &TreeId::new("tree-01").unwrap(),
            crate::tip::ListingPhase::All,
            &witnesses,
            &std::collections::BTreeSet::new(),
        )
        .unwrap();
    let waiting = listed.unlisted.iter().find(|u| u.family == "unit");
    assert!(waiting.is_none(), "{waiting:?}");
    // No witness names `unit:other`, so the train owes nothing for it.
    assert_eq!(listed.dropped_witnesses, [name("unit:retired")]);
}
