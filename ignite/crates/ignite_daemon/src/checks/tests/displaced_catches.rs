use super::*;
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

#[test]
fn displacement_excludes_switched_off_catches_in_a_deferred_family() {
    let mut world = recent_catch_world_with(CheckState::Off);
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
