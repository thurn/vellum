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
