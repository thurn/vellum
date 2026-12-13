use super::*;
use crate::tip::waiver::Waivers;
use ignite_core::tipround::waiver::PlatformWaiver;

#[test]
fn a_waiver_never_masks_a_failure_a_witness_or_another_missing_platform() {
    let now = Timestamp::EPOCH;
    let grant = PlatformWaiver {
        id: 7,
        platform: Os::Windows,
        scope: "unit".into(),
        host: "peer".into(),
        scheduled: false,
        actor: "operator".into(),
        missing_proof: "offline".into(),
        expires_at: now.plus_seconds(1.0),
    };
    let mut state = Waivers {
        grants: vec![grant],
        ..Default::default()
    };
    let peer = windows_check('a', false);
    let mut checks = vec![peer.clone()];
    let mut unlisted = vec![crate::tip::Unlisted {
        name: name("unit:listing"),
        family: "unit".into(),
        message: "missing".into(),
        reportable: false,
        platforms: vec![Os::Macos, Os::Windows],
    }];
    let verdict = crate::tip::TipRun {
        check: peer.check.clone(),
        input_hash: None,
        advisory: None,
        failure_key: Some(peer.key.clone()),
        outcome: Outcome::Fail,
        output: None,
        reason: None,
        build: None,
    };
    let mut deferred = std::collections::BTreeMap::new();
    state.defer(
        now,
        &[peer.check.clone()].into(),
        &mut checks,
        &mut unlisted,
        &std::collections::HashMap::new(),
        &mut deferred,
    );
    assert_eq!(checks.len(), 1);
    assert_eq!(unlisted[0].platforms.len(), 2);
    assert!(state.used.is_empty());
    state.defer(
        now,
        &std::collections::HashSet::new(),
        &mut checks,
        &mut unlisted,
        &[(peer.key.clone(), verdict)].into(),
        &mut deferred,
    );
    assert_eq!(checks.len(), 1);
    assert_eq!(unlisted[0].platforms, [Os::Macos]);
    assert_eq!(state.used.len(), 1);
    state.defer(
        now.plus_seconds(1.0),
        &std::collections::HashSet::new(),
        &mut checks,
        &mut unlisted,
        &std::collections::HashMap::new(),
        &mut deferred,
    );
    assert_eq!(checks.len(), 1);
    state.defer(
        now,
        &std::collections::HashSet::new(),
        &mut checks,
        &mut unlisted,
        &std::collections::HashMap::new(),
        &mut deferred,
    );
    assert!(checks.is_empty());
    assert_eq!(state.used.len(), 2);
    assert!(state.accept(None).is_err());
}

#[test]
fn a_real_push_confirms_the_peer_gap_and_keeps_the_receipt_with_the_prefix() {
    use crate::checks::Scoring;
    use crate::testhub::SpyHub;
    use ignite_core::tipround::{shared::Policy, waiver::Change};
    use ignite_store::hub::{candidate_round, tip_coverage::waiver};
    use std::sync::Mutex;

    let world = World::new();
    let tip = commit("bbbb001");
    world.work.add_landing("tk.1", &[tip.as_str()], &["src/a"]);
    world.land(&tip);
    world.hub.set_open_regressions(Vec::new());
    let mut ctx = world.ctx("m-1");
    ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Linux);
    ctx.config.candidate.enabled = true;
    ctx.config.candidate.canonical_hosts =
        [(Os::Linux, "local".into()), (Os::Windows, "peer".into())].into();
    ctx.config.candidate.landings = 1;
    ctx.config.candidate.budget_cpu_minutes = 1;
    let mut db = ignite_store::hub::open_in_memory().unwrap();
    db.execute_batch(
        "INSERT INTO machines (id,name,os,cores,memory_mb,families,version,last_seen)
        VALUES('m-1','local','linux',4,4096,'[]','aaaa','1970-01-01T00:00:00.000Z'),
              ('m-2','peer','windows',4,4096,'[]','aaaa','1969-12-31T22:00:00.000Z');",
    )
    .unwrap();
    let mut policy = Policy::from_config(&ctx.config);
    policy
        .native
        .insert("unit".to_string(), [Os::Windows].into());
    candidate_round::publish(&db, &policy).unwrap();
    candidate_round::accept(&db, &tip, Timestamp::EPOCH, false).unwrap();
    waiver::change(
        &mut db,
        &Change {
            platform: Os::Windows,
            scope: "unit".into(),
            clear: false,
            hours: Some(1),
            reason: Some("host offline".into()),
        },
        "operator",
        Timestamp::EPOCH,
    )
    .unwrap();
    let db = Arc::new(Mutex::new(db));
    ctx.hub = Arc::new(
        SpyHub::new(world.hub.clone())
            .with_candidates(db.clone())
            .with_verifier(ctx.machine.clone()),
    );
    *world.work.scoring.lock().unwrap() = Some(Scoring::default());
    *world.work.exact_landing_ranges.lock().unwrap() = true;
    let mut local = world.verifier().with_host("local");
    let peer = windows_check('c', false);
    world.work.set_checks(&tip, vec![check("a", 'a'), peer]);
    assert_eq!(local.next_target(&ctx).unwrap(), Some(tip.clone()));
    let outcome = local.verify(&ctx, &tip).unwrap();
    assert!(
        matches!(outcome, TipOutcome::VerifiedWithDeferrals { .. }),
        "{outcome:?}"
    );
    assert_eq!(world.master(), tip);
    assert_eq!(
        db.lock()
            .unwrap()
            .query_row("SELECT prefix_sha FROM waived_promotions", [], |r| r
                .get::<_, String>(0))
            .unwrap(),
        tip.as_str()
    );
}
