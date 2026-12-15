//! Two canonical hosts verifying one candidate with family shares on: which host runs each
//! portable family, and what the other host waits for.

use super::*;
use crate::checks::Scoring;
use ignite_core::tipround::shared::Policy;
use ignite_store::hub::candidate_round;

/// A Linux host `local` and a macOS host `peer` that verify candidates together. `local` runs
/// the portable families `unit` and `lint`, but its `tip_families` names only `unit`.
fn two_hosts(world: &World) -> (Context, TipVerifier, Context, TipVerifier) {
    let (mut ctx, linux, db) = shared::recovery(world);
    ctx.config.candidate.budget_cpu_minutes = 180;
    ctx.config.gate.zero_extra_builds = true;
    ctx.config.gate.family_shares = true;
    let mut peer = ctx.config.machine["local"].clone();
    peer.os = Some(Os::Macos);
    ctx.config.machine.insert("peer".into(), peer);
    let local = ctx.config.machine.get_mut("local").unwrap();
    local.families = Some(vec!["unit".into(), "lint".into()]);
    local.tip_families = Some(vec!["unit".into()]);
    ctx.config
        .candidate
        .canonical_hosts
        .insert(Os::Macos, "peer".into());
    let mut policy = Policy::from_config(&ctx.config);
    policy.rotation.insert("unit".into());
    policy.protected = Some(std::collections::BTreeSet::new());
    candidate_round::publish(&db.lock().unwrap(), &policy).unwrap();
    let mut mac = ctx.clone();
    mac.machine = MachineId::new("m-2").unwrap();
    (ctx, linux, mac, world.verifier().with_host("peer"))
}

/// The checks each round ran, by name.
fn ran(world: &World) -> Vec<CheckName> {
    world
        .work
        .runs()
        .iter()
        .flat_map(|run| run.2.clone())
        .collect()
}

/// At tip 4e1b3b3 the macOS host waited forever for portable checks assigned to the Linux host:
/// listings of families the Linux host does not verify in tip rounds, and checks it never ran.
/// Here the portable family `unit` goes to Linux, which runs some of its four checks and leaves
/// the rest to the hub's nightly selection. The family `lint`, which Linux's `tip_families`
/// leaves out, goes to macOS. macOS runs `lint` and its native check, waits for none of the
/// checks Linux deferred, and moves `master`.
#[test]
fn a_peer_promotes_without_the_portable_checks_the_portable_verifier_deferred() {
    let world = World::new();
    let tip = commit("bbbb001");
    world.land(&tip);
    world.work.add_landing("tk.1", &[tip.as_str()], &["src/a"]);
    let (ctx, mut linux, mac, mut peer) = two_hosts(&world);
    assert_eq!(ctx.config.portable_verifier("unit"), Some(Os::Linux));
    assert_eq!(ctx.config.portable_verifier("lint"), Some(Os::Macos));

    let unit: Vec<_> = (0..4).map(|i| check(&format!("task{i}"), 'a')).collect();
    let mut lint = check("style", 'b');
    lint.check = name("lint:style");
    lint.key.check = lint.check.clone();
    lint.family = "lint".into();
    let mut native = check("native", 'c');
    native.key.platform = Some(Os::Macos);
    // Each `unit` check costs half of the family's share, so the family overflows into the
    // nightly selection.
    *world.work.scoring.lock().unwrap() = Some(Scoring {
        areas: vec![],
        checks: unit
            .iter()
            .chain([&lint, &native])
            .map(|c| {
                let mut score = budget::scored(c.check.as_str(), 0);
                score.share = Some(ignite_core::score::shares::Share {
                    value: 1.0,
                    seconds: 60.0,
                    limit: 120.0,
                });
                score
            })
            .collect(),
    });
    let mut checks = unit.clone();
    checks.extend([lint.clone(), native.clone()]);
    world.work.set_checks(&tip, checks);
    assert_eq!(linux.next_target(&ctx).unwrap(), Some(tip.clone()));
    assert_eq!(peer.next_target(&mac).unwrap(), Some(tip.clone()));

    // Linux runs only its own share of `unit`, and waits for the macOS results.
    assert!(matches!(
        linux.verify(&ctx, &tip).unwrap(),
        TipOutcome::Waiting { .. }
    ));
    let on_linux = ran(&world);
    assert!(
        !on_linux.is_empty() && on_linux.len() < unit.len(),
        "{on_linux:?}"
    );
    assert!(
        on_linux.iter().all(|c| unit.iter().any(|u| u.check == *c)),
        "{on_linux:?}"
    );

    assert_eq!(peer.verify(&mac, &tip).unwrap(), TipOutcome::Verified);
    assert_eq!(world.master(), tip);
    let on_mac: Vec<_> = ran(&world).into_iter().skip(on_linux.len()).collect();
    assert!(on_mac.contains(&lint.check), "{on_mac:?}");
    assert!(on_mac.contains(&native.check), "{on_mac:?}");
    assert!(
        on_mac.iter().all(|c| !unit.iter().any(|u| u.check == *c)),
        "{on_mac:?}"
    );
}

/// A portable family goes to a canonical host that verifies it in tip rounds. A host whose
/// `tip_families` leaves it out lists none of its checks, so the next host takes it.
#[test]
fn a_portable_family_goes_to_a_host_whose_tip_families_name_it() {
    let world = World::new();
    let (mut ctx, _, _, _) = two_hosts(&world);
    assert_eq!(ctx.config.portable_verifier("unit"), Some(Os::Linux));
    assert_eq!(ctx.config.portable_verifier("lint"), Some(Os::Macos));
    // Scheduled runs outside tip rounds still go to the first host that runs the family.
    assert_eq!(ctx.config.portable_scheduler("lint"), Some(Os::Linux));
    // With no host verifying it in tip rounds, the first that runs it at all keeps it.
    ctx.config.machine.get_mut("peer").unwrap().families = Some(vec!["unit".into()]);
    assert_eq!(ctx.config.portable_verifier("lint"), Some(Os::Linux));
}

#[test]
fn an_offline_portable_verifier_fails_over_to_an_online_canonical_host() {
    let world = World::new();
    let (ctx, _, _, _) = two_hosts(&world);
    assert_eq!(ctx.config.portable_verifier("unit"), Some(Os::Linux));
    let off = [Os::Linux].into();
    assert_eq!(
        ctx.config.portable_verifier_without("unit", &off),
        Some(Os::Macos)
    );
    // If every eligible host is offline, fall back to the configured owner.
    let all_off = [Os::Linux, Os::Macos].into();
    assert_eq!(
        ctx.config.portable_verifier_without("unit", &all_off),
        Some(Os::Linux)
    );
}

/// In a release train the portable families go to the macOS host first, so the train needs
/// no Linux host when Linux's native checks are all deferred. The hosts that run portable
/// families on a schedule, outside tip rounds, keep preferring Linux.
#[test]
fn a_train_gives_portable_families_to_macos_and_schedules_stay_on_linux() {
    let world = World::new();
    let (mut ctx, ..) = two_hosts(&world);
    assert_eq!(ctx.config.portable_verifier("unit"), Some(Os::Linux));
    ctx.config.train.enabled = true;
    ctx.config.repository.train = Some("refs/builds/train".into());
    assert_eq!(ctx.config.portable_verifier("unit"), Some(Os::Macos));
    assert_eq!(ctx.config.portable_verifier("lint"), Some(Os::Macos));
    let off = [Os::Macos].into();
    assert_eq!(
        ctx.config.portable_verifier_without("unit", &off),
        Some(Os::Linux)
    );
    assert_eq!(ctx.config.portable_scheduler("unit"), Some(Os::Linux));
}
