//! After its first confirmed failure, a landing's gate goes on for a while with the checks that
//! need no build, so that one refusal names every failure it can find cheaply.

use ignite_core::protocol::hub::RunStage;
use ignite_core::traits::Builds as _;

use super::*;
use crate::checks::gate::GateRun;

fn tree() -> TreeId {
    TreeId::new("tree-01").unwrap()
}

/// A family of the always set that needs a product of its own, so that the gate runs it in its
/// queue and not in the pre-pass, which already names every failure.
fn family(name: &str) -> String {
    format!(
        "[product.{name}-out]\nbuild = \"make {name}\"\ninputs = [\"src\"]\noutputs = [\"{name}\"]\n\
         [family.{name}]\nkind = \"regression\"\nadapter = \"jsonl\"\nplatforms = \"any\"\n\
         always = true\nneeds = [\"{name}-out\"]\nlist_needs = []\nlist = \"lister\"\n\
         run = \"runner {{checks}}\"\ninputs = [\"src\"]\n"
    )
}

/// A gate over families of one check each, `<family>:x`, of which `built` have their product.
fn gated_world(families: &[&str], built: &[&str]) -> World {
    let manifest: String = families.iter().map(|name| family(name)).collect();
    let mut world = world(&manifest, &["src/a.py"], FakeHistory::default());
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.gate.stream_fail_fast = true;
    world.git.set_tree_id(&world.dir, "exact");
    world.launcher.cores_free.store(true, Ordering::SeqCst);
    let listing = families
        .iter()
        .map(|name| format!("{{\"check\":\"{name}:x\"}}"));
    *world.launcher.listing.lock().unwrap() = listing.collect::<Vec<_>>().join("\n");
    for name in built {
        world.builds.ensure(&tree(), &format!("{name}-out"), &[]);
    }
    world
}

fn fails(world: &World, check: &str) {
    world.launcher.script(check, &[Some("fail"), Some("fail")]);
}

fn land(world: &World) -> GateRun {
    let options = RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        rerun: false,
        ticket: Some("tk.7".parse().unwrap()),
        session: None,
        reserve: None,
    };
    world.checks.gate(&world.ctx, &tree(), &options)
}

fn runs_of(world: &World, check: &str) -> usize {
    let commands = world.launcher.commands("runner");
    commands
        .iter()
        .filter(|c| c[1..].contains(&check.to_owned()))
        .count()
}

/// A change broke `alpha` and `beta`. The gate stopped at the first, so the worker landed again
/// only to learn of the second. The product of `gamma` is not built, so it does not run.
#[test]
fn one_refusal_names_every_failure_whose_product_is_built() {
    let world = gated_world(&["alpha", "beta", "gamma"], &["alpha", "beta"]);
    fails(&world, "alpha:x");
    fails(&world, "beta:x");

    let gated = land(&world);

    let mut failed = gated.confirmed_failures().unwrap();
    failed.sort();
    assert_eq!(failed, [name("alpha:x"), name("beta:x")]);
    assert_eq!(runs_of(&world, "beta:x"), 2, "a rerun confirms the second");
    assert_eq!(runs_of(&world, "gamma:x"), 0);
    let built = world.builds.requests();
    assert!(
        built.iter().all(|(_, product, _)| product != "gamma-out"),
        "{built:?}"
    );
    let text = verbs::render(&verbs::gate_lines(&gated));
    assert!(
        text.contains("alpha:x") && text.contains("beta:x"),
        "{text}"
    );
    assert!(
        text.contains("stopped  at the first fault: 1 check not run"),
        "{text}"
    );
}

/// Each command takes 100 seconds. The third starts 100 seconds after the first failure was
/// confirmed and the fourth would start after 200, which is past the limit.
#[test]
fn the_gate_ends_three_minutes_after_its_first_failure() {
    let names = ["alpha", "beta", "gamma", "delta"];
    let mut world = gated_world(&names, &names);
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    world.ctx.clock = clock.clone();
    for check in names {
        fails(&world, &format!("{check}:x"));
    }
    *world.launcher.on_run.lock().unwrap() = Some(Box::new(move || clock.advance(100.0)));

    let gated = land(&world);

    // Two runs confirm the first failure. The second family fails and its rerun starts within
    // the limit and confirms it. Nothing starts after that.
    assert_eq!(gated.confirmed_failures().unwrap().len(), 2);
    assert_eq!(world.launcher.commands("runner").len(), 4);
    assert_eq!(gated.run.skipped, 2);
}

/// On a fleet machine the extra checks would take cores from other work.
#[test]
fn a_fleet_machine_looks_no_further_while_a_command_waits_for_cores() {
    let names = ["alpha", "beta"];
    let mut world = gated_world(&names, &names);
    fails(&world, "alpha:x");
    fails(&world, "beta:x");
    world.launcher.cores_free.store(false, Ordering::SeqCst);

    let gated = land(&world);

    assert_eq!(gated.confirmed_failures().unwrap().len(), 1);
    assert_eq!(gated.run.skipped, 1);

    // A cloud container has no other work.
    world.ctx.machine = MachineId::new("cloud-session").unwrap();
    world.git.set_tree_id(&world.dir, "next");
    let next = Oid::new("b".repeat(40)).unwrap();
    world.git.set_object("src", next);
    fails(&world, "alpha:x");
    fails(&world, "beta:x");
    let gated = land(&world);
    assert_eq!(gated.confirmed_failures().unwrap().len(), 2, "{gated:?}");
}

/// A landing compares its failures with `staging` only when the gate has no other fault. A check
/// that cannot run after the first failure must not turn the refusal into an incomplete gate.
#[test]
fn a_check_that_cannot_be_judged_after_the_first_failure_counts_as_not_run() {
    let names = ["alpha", "beta"];
    let world = gated_world(&names, &names);
    for check in ["alpha:x", "beta:x"] {
        fails(&world, check);
    }
    // Whichever family runs second cannot run its check.
    let launcher = world.launcher.clone();
    let runs = AtomicU64::new(0);
    *world.launcher.on_run.lock().unwrap() = Some(Box::new(move || {
        if runs.fetch_add(1, Ordering::SeqCst) == 1 {
            for check in ["alpha:x", "beta:x"] {
                if launcher.outcomes.lock().unwrap()[check].len() == 2 {
                    launcher.script(check, &[Some("cannot-run")]);
                }
            }
        }
    }));

    let gated = land(&world);

    assert_eq!(gated.confirmed_failures().unwrap().len(), 1, "{gated:?}");
    assert_eq!(gated.run.skipped, 1);
}
