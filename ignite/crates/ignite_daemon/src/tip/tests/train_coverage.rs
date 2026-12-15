use super::*;
use crate::tip::coverage::Scope;

#[test]
fn train_required_keeps_failed_checks_and_missing_listings_on_configured_platforms() {
    let world = World::new();
    let mut ctx = world.ctx("m-1");
    ctx.config.candidate.enabled = true;
    ctx.config.train.enabled = true;
    ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Macos);
    let path = ignite_core::test_files::temp_dir().join("train-coverage.db");
    let pool = Pool::new(local::open(&path).unwrap());
    let mut verifier = world
        .verifier()
        .with_host("local")
        .with_memory(local::open(&path).unwrap());
    verifier.displaced_catches.insert(name("unit:repair"));
    set_notice(
        &world,
        &ctx,
        &pool,
        FleetNotice {
            version: 1,
            off_platforms: [Os::Windows].into(),
            ..FleetNotice::default()
        },
    );

    let last = commit("aaaa000");
    let head = commit("bbbb000");
    let coverage = ctx.hub.tip_coverage().unwrap();
    let scope = Scope::new(&ctx, &verifier, &last, &head, &coverage).unwrap();
    let sampled_out = windows_check('a', false);
    world.store(&sampled_out.key, Outcome::Fail, "windows");
    let mut repair = check("repair", 'b');
    repair.key.platform = Some(Os::Windows);
    repair.runnable = false;

    let missing = Unlisted {
        name: name("unit:listing"),
        family: "unit".into(),
        message: "missing Windows listing".into(),
        reportable: false,
        platforms: vec![Os::Windows],
    };
    let mut unsupported = missing.clone();
    unsupported.platforms = vec![Os::Linux];
    let deferrable = [("unit".into(), vec![Os::Windows, Os::Linux])].into();

    let required = scope
        .required(
            &ctx,
            vec![sampled_out.clone(), repair.clone()],
            vec![missing.clone(), unsupported],
            &deferrable,
        )
        .unwrap();
    assert_eq!(required.checks, [sampled_out, repair]);
    assert_eq!(required.cached[0].as_ref().unwrap().outcome, Outcome::Fail);
    assert!(required.cached[1].is_none());
    assert_eq!(required.unlisted, [missing]);
    assert!(required.deferred.is_empty());
}
