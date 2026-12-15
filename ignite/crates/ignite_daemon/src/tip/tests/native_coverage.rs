use super::*;

#[test]
fn native_sweeps_keep_missing_platforms_visible_and_the_rollback_restores_candidates() {
    use ignite_core::{manifest::Manifest, tipround::native::schedules};
    let mut config = World::new().ctx("m-1").config;
    let manifest = Manifest::from_files(&[(
        "checks/test.toml".into(),
        r#"
[family.smoke]
kind="regression"
adapter="jsonl"
platforms=["windows","macos"]
native_tier="scheduled"
list="list"
run="run {checks}"
inputs=["src"]
"#
        .into(),
    )])
    .unwrap();
    config.candidate.enabled = true;
    assert!(schedules(&config, &manifest).is_empty());
    config.gate.zero_extra_builds = true;
    let jobs = schedules(&config, &manifest);
    assert_eq!(jobs.len(), 2);
    assert!(jobs.iter().any(|s| s.host.as_deref() == Some("windows")));
    assert!(
        jobs.iter()
            .any(|s| s.platform == Os::Macos && s.host.is_none())
    );
    config.candidate.enabled = false;
    assert!(schedules(&config, &manifest).is_empty());
}

#[test]
fn a_local_witness_never_waives_the_foreign_listing_of_the_same_family() {
    use crate::tip::coverage::Scope;
    let world = World::new();
    let mut ctx = world.ctx("m-1");
    ctx.config.candidate.enabled = true;
    let mut verifier = world.verifier();
    let local = check("a", 'a');
    verifier.displaced_catches.insert(local.check.clone());
    let coverage = ctx.hub.tip_coverage().unwrap();
    let scope = Scope::new(
        &ctx,
        &verifier,
        &commit("aaaa000"),
        &commit("bbbb000"),
        &coverage,
    )
    .unwrap();
    let missing = Unlisted {
        family: local.family.clone(),
        name: name("unit:listing"),
        message: "missing Windows listing".into(),
        reportable: false,
        platforms: vec![Os::Windows],
    };
    let platforms = [(local.family.clone(), vec![Os::Windows])].into();
    let mut peer = local.clone();
    peer.key.platform = Some(Os::Windows);
    peer.runnable = false;
    let set = scope
        .required(&ctx, vec![local], vec![missing.clone()], &platforms)
        .unwrap();
    assert_eq!(set.unlisted, [missing]);
    assert!(set.deferred.is_empty());
    let set = scope
        .required(&ctx, vec![peer.clone()], Vec::new(), &platforms)
        .unwrap();
    assert_eq!(set.checks, [peer]);
    assert!(set.deferred.is_empty());
}

#[test]
fn a_witness_still_defers_a_platform_with_no_machine_that_runs_its_family() {
    use crate::tip::coverage::Scope;
    use ignite_core::config::Machine;
    let world = World::new();
    let mut ctx = world.ctx("m-1");
    ctx.config.candidate.enabled = true;
    // The only declared machine is a Mac, so nothing can ever run the family on Windows.
    ctx.config.machine.clear();
    ctx.config.machine.insert(
        "mac".to_owned(),
        Machine {
            os: Some(Os::Macos),
            ..Machine::default()
        },
    );
    let mut verifier = world.verifier();
    let local = check("a", 'a');
    verifier.displaced_catches.insert(local.check.clone());
    let coverage = ctx.hub.tip_coverage().unwrap();
    let scope = Scope::new(
        &ctx,
        &verifier,
        &commit("aaaa000"),
        &commit("bbbb000"),
        &coverage,
    )
    .unwrap();
    let missing = Unlisted {
        family: local.family.clone(),
        name: name("unit:listing"),
        message: "missing Windows listing".into(),
        reportable: false,
        platforms: vec![Os::Windows],
    };
    let platforms = [(local.family.clone(), vec![Os::Windows])].into();
    let set = scope
        .required(&ctx, vec![local], vec![missing], &platforms)
        .unwrap();
    assert!(set.unlisted.is_empty());
    assert_eq!(
        set.deferred.get(&Os::Windows),
        Some(&vec![name("unit:listing")])
    );
}

#[test]
fn a_displaced_witness_defers_an_offline_deferred_platform() {
    use crate::tip::coverage::Scope;
    use ignite_core::fleet::FleetNotice;
    let world = World::new();
    let mut ctx = world.ctx("m-1");
    ctx.config.candidate.enabled = true;
    ctx.config
        .candidate
        .canonical_hosts
        .insert(Os::Macos, "local".to_owned());
    ctx.config
        .candidate
        .canonical_hosts
        .insert(Os::Windows, "windows".to_owned());
    ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Macos);
    let mut verifier = world.verifier().with_host("local");
    let local = check("a", 'a');
    verifier.displaced_catches.insert(local.check.clone());
    let mut peer = local.clone();
    peer.key.platform = Some(Os::Windows);
    peer.runnable = false;
    let missing = Unlisted {
        family: local.family.clone(),
        name: name("unit:listing"),
        message: "missing Windows listing".into(),
        reportable: false,
        platforms: vec![Os::Windows],
    };
    let platforms = [(local.family.clone(), vec![Os::Windows])].into();
    let notice = FleetNotice {
        off_platforms: [Os::Windows].into(),
        ..FleetNotice::default()
    };
    let conn = ignite_store::local::open_in_memory().unwrap();
    crate::fleet_notice::write(&conn, &notice).unwrap();
    verifier = verifier.with_memory(conn);
    let coverage = ctx.hub.tip_coverage().unwrap();
    let scope = Scope::new(
        &ctx,
        &verifier,
        &commit("aaaa000"),
        &commit("bbbb000"),
        &coverage,
    )
    .unwrap();
    let set = scope
        .required(&ctx, vec![local.clone(), peer], vec![missing], &platforms)
        .unwrap();
    assert_eq!(set.checks, [local]);
    assert!(set.unlisted.is_empty());
    assert_eq!(
        set.deferred.get(&Os::Windows),
        Some(&vec![name("unit:a"), name("unit:listing")])
    );
}

#[test]
fn an_offline_canonical_host_defers_native_checks_without_defer_platforms() {
    use crate::tip::coverage::Scope;
    use ignite_core::fleet::FleetNotice;
    let world = World::new();
    let mut ctx = world.ctx("m-1");
    ctx.config.candidate.enabled = true;
    ctx.config
        .candidate
        .canonical_hosts
        .insert(Os::Macos, "local".to_owned());
    ctx.config
        .candidate
        .canonical_hosts
        .insert(Os::Linux, "linux".to_owned());
    ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Macos);
    let mut linux = ctx.config.machine["local"].clone();
    linux.os = Some(Os::Linux);
    ctx.config.machine.insert("linux".into(), linux);
    let mut verifier = world.verifier().with_host("local");
    let local = check("a", 'a');
    verifier.displaced_catches.insert(local.check.clone());
    let mut peer = local.clone();
    peer.key.platform = Some(Os::Linux);
    peer.runnable = false;
    let missing = Unlisted {
        family: local.family.clone(),
        name: name("unit:listing"),
        message: "missing Linux listing".into(),
        reportable: false,
        platforms: vec![Os::Linux],
    };
    let notice = FleetNotice {
        off_platforms: [Os::Linux].into(),
        ..FleetNotice::default()
    };
    let conn = ignite_store::local::open_in_memory().unwrap();
    crate::fleet_notice::write(&conn, &notice).unwrap();
    verifier = verifier.with_memory(conn);
    let coverage = ctx.hub.tip_coverage().unwrap();
    let scope = Scope::new(
        &ctx,
        &verifier,
        &commit("aaaa000"),
        &commit("bbbb000"),
        &coverage,
    )
    .unwrap();
    let set = scope
        .required(
            &ctx,
            vec![local.clone(), peer],
            vec![missing],
            &BTreeMap::new(),
        )
        .unwrap();
    assert_eq!(set.checks, [local]);
    assert!(set.unlisted.is_empty());
    assert_eq!(
        set.deferred.get(&Os::Linux),
        Some(&vec![name("unit:a"), name("unit:listing")])
    );
}

#[test]
fn native_schedules_keep_eligible_cross_builds_and_drop_only_unassigned_deferred_hosts() {
    use ignite_core::{manifest::Manifest, tipround::native::schedules};
    let mut config = World::new().ctx("m-1").config;
    let mut mac = config.machine.remove("windows").unwrap();
    mac.os = Some(Os::Macos);
    config.machine.insert("mac".to_owned(), mac);
    config.machine.get_mut("local").unwrap().os = Some(Os::Linux);
    config.candidate.enabled = true;
    config.gate.zero_extra_builds = true;
    let mut declarations = String::new();
    for (name, platforms, deferred) in [
        ("cross", "{ any_of=['linux','macos'] }", "['linux']"),
        ("integration", "['linux']", "['linux']"),
        ("smoke", "['linux']", "['linux']"),
        ("bundle", "['linux']", "['linux']"),
        ("swap", "['linux']", "['linux']"),
        ("mobile", "['macos']", "[]"),
        ("package", "['macos']", "[]"),
        (
            "portable",
            "['macos','windows','linux']",
            "['windows','linux']",
        ),
    ] {
        use std::fmt::Write;
        writeln!(
            declarations,
            r#"
[family.{name}]
kind="regression"
adapter="jsonl"
platforms={platforms}
defer_platforms={deferred}
native_tier="scheduled"
schedule_hours=6
list="list"
run="run {{checks}}"
inputs=["src"]
"#
        )
        .unwrap();
    }
    let manifest = Manifest::from_files(&[("checks/test.toml".into(), declarations)]).unwrap();
    let jobs = schedules(&config, &manifest);
    assert_eq!(jobs.len(), 9);
    assert_eq!(
        jobs.iter()
            .filter(|s| s.host.as_deref() == Some("local"))
            .count(),
        6
    );
    assert_eq!(
        jobs.iter()
            .filter(|s| s.host.as_deref() == Some("mac"))
            .count(),
        3
    );
    assert_eq!(jobs.iter().filter(|s| s.family == "portable").count(), 2);
    assert!(
        jobs.iter()
            .any(|s| s.family == "cross" && s.platform == Os::Linux)
    );
}
