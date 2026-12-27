//! Landings that change the repository's pinned compiler, against a fleet whose machines have
//! the compilers each test gives them.

use ignite_core::fleet::MachineState;
use ignite_core::ids::Oid;
use ignite_core::protocol::fleet::{FleetVersions, MachineVersion};
use ignite_core::toolchain::{Installed, Rollout, Toolchain};

use super::repo::hex;
use super::verdict::in_verdict_mode;
use super::*;

const FILE: &str = "rust-toolchain.toml";
const OLD: &str = "[toolchain]\nchannel = \"1.98.1\"\n";
const NEW: &str = "[toolchain]\nchannel = \"1.101.0\"\n";
const TREE: &str = "tree-01";

fn machine(versions: &[&str]) -> MachineVersion {
    let installed = |version: &&str| Installed {
        version: (*version).to_owned(),
        components: ["rustc-aarch64-apple-darwin".to_owned()].into(),
    };
    MachineVersion {
        machine: MachineId::new("m-2").unwrap(),
        name: "other".to_owned(),
        version: "aaaaaaa".to_owned(),
        last_seen: Timestamp::EPOCH,
        state: MachineState::Active,
        state_until: None,
        toolchains: Some(versions.iter().map(installed).collect()),
    }
}

/// A world whose repository pins `pin` and plans the upgrade from the old compiler to the new
/// one, on a fleet of one machine with the compilers `versions`.
fn world_at(pin: &str, versions: &[&str]) -> World {
    let mut world = world_with_checks(vec![("unit:a", vec!["a.txt", FILE])]);
    for text in [OLD, NEW] {
        let blob = Oid::new(hex(text)).unwrap();
        (world.git.texts.lock().unwrap()).insert(blob, text.to_owned());
    }
    world.git.land_other(&[(FILE, pin)]);
    world.ctx.config.toolchain = Some(Toolchain {
        file: FILE.to_owned(),
        candidate: vec!["unit:a".parse().unwrap()],
        rollout: Some(Rollout {
            owner: "ada".to_owned(),
            from: "1.98.1".to_owned(),
            to: "1.101.0".to_owned(),
            first_cut: Timestamp::EPOCH.plus_seconds(4.0 * 3600.0),
            expected_checks: 600_000,
            budget_minutes: 420,
            cloud_image: None,
        }),
    });
    set_fleet(&world, versions);
    world
}

fn set_fleet(world: &World, versions: &[&str]) {
    world.hub.hub.set_fleet_versions(FleetVersions {
        hub_version: "aaaaaaa".to_owned(),
        machines: vec![machine(versions)],
    });
}

fn land(world: &World, args: &[&str]) -> Reply {
    let req = world.request("land", TREE, "local_a", args);
    let mut ctx = world.ctx.clone();
    ctx.session.clone_from(&req.session);
    ctx.tree = Some(TreeId::new(TREE).unwrap());
    LandVerb {
        landing: world.landing.clone(),
    }
    .run(&ctx, &req)
}

#[track_caller]
fn refused(world: &World, reply: &Reply, why: &str) {
    assert_eq!(reply.exit, Exit::Usage, "{}", reply.text);
    assert!(reply.text.contains(why), "{}", reply.text);
    assert!(world.git.pushes().is_empty());
    assert!(world.gate.judged.lock().unwrap().is_empty());
}

#[test]
fn a_planned_pin_lands_after_its_candidate_checks_pass_in_the_tickets_own_tree() {
    for verdict in [false, true] {
        let mut world = world_at(OLD, &["1.98.1", "1.101.0"]);
        if verdict {
            world = in_verdict_mode(world);
        }
        world.hold(TREE, "t.1", "local_a", &[(FILE, NEW)]);

        let ready = land(&world, &["--preflight"]);

        assert_eq!(ready.exit, Exit::Success, "{}", ready.text);
        assert!(ready.text.contains("owner ada"), "{}", ready.text);
        assert!(world.git.pushes().is_empty());
        let ran = world.gate.checks_runs.lock().unwrap().clone();
        let own = PathBuf::from("/ignite-test-trees/tree-01");
        assert_eq!(ran, [(own, vec!["unit:a".to_owned()])]);

        let landed = land(&world, &[]);

        assert_eq!(landed.exit, Exit::Success, "{}", landed.text);
        assert_eq!(world.git.pushes().len(), 1);
    }
}

/// On 2026-12-27 a new pin landed while one machine had only the new compiler, and a release
/// train cut with the old one lost its results there.
#[test]
fn a_pin_is_refused_before_any_gate_while_a_machine_lacks_either_compiler() {
    for (versions, lacks) in [(["1.101.0"], "1.98.1"), (["1.98.1"], "1.101.0")] {
        for verdict in [false, true] {
            let mut world = world_at(OLD, &versions);
            if verdict {
                world = in_verdict_mode(world);
            }
            world.hold(TREE, "t.1", "local_a", &[(FILE, NEW)]);

            let reply = land(&world, &[]);

            refused(&world, &reply, &format!("other lacks {lacks}"));
            // A candidate build is not worth starting while anything else is wrong.
            assert!(world.gate.checks_runs.lock().unwrap().is_empty());
        }
    }
}

/// The toolchain file lists no target that only some machines cross-compile for.
#[test]
fn a_pin_is_refused_while_a_machine_lacks_a_target_its_old_compiler_has() {
    let world = world_at(OLD, &[]);
    let mut other = machine(&["1.98.1", "1.101.0"]);
    let old = &mut other.toolchains.as_mut().unwrap()[0];
    (old.components).insert("rust-std-aarch64-linux-android".to_owned());
    world.hub.hub.set_fleet_versions(FleetVersions {
        hub_version: "aaaaaaa".to_owned(),
        machines: vec![other],
    });
    world.hold(TREE, "t.1", "local_a", &[(FILE, NEW)]);

    let reply = land(&world, &[]);

    refused(
        &world,
        &reply,
        "other lacks the targets aarch64-linux-android",
    );
    assert!(world.gate.checks_runs.lock().unwrap().is_empty());
}

#[test]
fn a_failed_candidate_check_refuses_the_pin() {
    let world = world_at(OLD, &["1.98.1", "1.101.0"]);
    world.hold(TREE, "t.1", "local_a", &[(FILE, NEW)]);
    (world.gate.broken_by.lock().unwrap()).push(("unit:a", FILE, NEW));

    refused(&world, &land(&world, &[]), "unit:a did not pass");
}

#[test]
fn a_tree_that_builds_with_another_compiler_than_its_pin_is_refused() {
    let world = world_at(OLD, &["1.98.1", "1.101.0"]);
    world.hold(TREE, "t.1", "local_a", &[(FILE, NEW)]);
    *world.gate.compiler.lock().unwrap() = Some("rustc 1.98.1 (abc 2026-11-01)".to_owned());

    refused(&world, &land(&world, &[]), "its compiler is rustc 1.98.1");
}

#[test]
fn a_pin_is_refused_while_the_inventory_or_the_plan_is_missing() {
    let mut world = world_at(OLD, &["1.98.1", "1.101.0"]);
    world.hold(TREE, "t.1", "local_a", &[(FILE, NEW)]);
    world.hub.hub.set_unreachable(true);
    refused(&world, &land(&world, &["--preflight"]), "cannot be read");
    world.hub.hub.set_unreachable(false);

    world.ctx.config.toolchain.as_mut().unwrap().rollout = None;
    refused(&world, &land(&world, &[]), "plans no change");
}

#[test]
fn a_new_pin_does_not_land_asynchronously() {
    let mut world = world_at(OLD, &["1.98.1", "1.101.0"]);
    world.ctx.config.pool.adaptive_dispatch = true;
    world.hold(TREE, "t.1", "local_a", &[(FILE, NEW)]);

    refused(&world, &land(&world, &["--async"]), "lands on its own");
}

#[test]
fn a_rollback_needs_only_the_compilers() {
    let world = world_at(NEW, &["1.98.1", "1.101.0"]);
    // Hours after the cut, with a machine that is down.
    world.clock.advance(30.0 * 3600.0);
    world.hold(TREE, "t.1", "local_a", &[(FILE, OLD)]);

    set_fleet(&world, &["1.101.0"]);
    refused(&world, &land(&world, &[]), "other lacks 1.98.1");
    set_fleet(&world, &["1.98.1", "1.101.0"]);
    let landed = land(&world, &[]);

    assert_eq!(landed.exit, Exit::Success, "{}", landed.text);
    assert!(world.gate.checks_runs.lock().unwrap().is_empty());
}

#[test]
fn any_other_change_lands_without_reading_the_fleet() {
    let world = world_at(OLD, &[]);
    world.hold(TREE, "t.1", "local_a", &[("a.txt", "mine")]);

    let ready = land(&world, &["--preflight"]);
    assert!(ready.text.contains("leaves the pinned compiler alone"));
    let landed = land(&world, &[]);

    assert_eq!(landed.exit, Exit::Success, "{}", landed.text);
}
