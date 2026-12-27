//! The hub keeps what it can of a verifier's evidence: it leaves out only the checks a fault
//! concerns, asks again for a displaced check no listing named, and joins evidence sent in
//! parts.

use super::*;
use ignite_core::tipround::shared::train::Budget;
use ignite_core::tipround::shared::train::upload::Upload;

fn key(check: &str, platform: Os) -> ResultKey {
    ResultKey {
        check: check.parse().unwrap(),
        hash: "ac".repeat(32).parse().unwrap(),
        platform: Some(platform),
    }
}

fn passing(conn: &Connection, lease: &Lease, platform: Os, keys: Vec<ResultKey>) -> Evidence {
    Evidence {
        pin: lease.pin.clone(),
        platform,
        policy_hash: policy(conn).unwrap().unwrap().train_hash(),
        listing_complete: true,
        required: keys.clone(),
        passed: keys,
        failed: vec![],
        dropped_witnesses: vec![],
        deferred: vec![],
        incomplete: vec![],
        failed_listings: Vec::new(),
        listing_failures: std::collections::BTreeMap::new(),
    }
}

fn evidence(lease: &Lease, evidence: Evidence) -> Action {
    Action::Evidence {
        lease: lease.clone(),
        evidence,
        relisted: false,
    }
}

fn stored(conn: &Connection, pin: &Pin, platform: Os) -> Evidence {
    train::evidence(conn, pin)
        .unwrap()
        .into_iter()
        .find(|e| e.platform == platform)
        .unwrap()
}

/// On December 16 four rounds of train 4 generation 3 were refused whole because of one
/// `client-test` key, and each threw away every verdict it carried. Only that key is left out.
#[test]
fn a_fault_in_one_check_leaves_out_only_that_check() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let own = key("unit:check", Os::Linux);
    let foreign = key("client-test:mac", Os::Macos);
    let mut faulty = passing(&conn, &lease, Os::Linux, vec![own.clone(), foreign]);
    faulty.required.push(own.clone());
    faulty.deferred.push(own.clone());
    let reply = send(&mut conn, &linux(), evidence(&lease, faulty), NOW).unwrap();
    assert_eq!(reply.refused.len(), 3, "{:?}", reply.refused);
    assert!(
        reply.refused[0].contains("client-test:mac"),
        "{:?}",
        reply.refused
    );
    let kept = stored(&conn, &pin, Os::Linux);
    assert_eq!(kept.required, vec![own.clone()]);
    assert_eq!(kept.passed, vec![own]);
    assert!(kept.deferred.is_empty());
    // The Linux verifier is complete, so the train waits only for macOS.
    let lease = claim(&mut conn, &mac(), &pin, Operation::Verify(Os::Macos), NOW);
    let mac_pass = passing(&conn, &lease, Os::Macos, vec![key("unit:check", Os::Macos)]);
    let reply = send(&mut conn, &mac(), evidence(&lease, mac_pass), NOW).unwrap();
    assert_eq!(reply.status.active.unwrap().phase, Phase::Promoting);
    // Evidence listed under another policy is still refused whole.
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let mut other = passing(&conn, &lease, Os::Linux, vec![key("unit:check", Os::Linux)]);
    other.policy_hash = "ef".repeat(32).parse().unwrap();
    let refused = send(&mut conn, &linux(), evidence(&lease, other), NOW).unwrap_err();
    assert!(
        refused.to_string().contains("another train policy"),
        "{refused}"
    );
}

/// On December 16 the hub refused train 4 generation 8's last evidence because no listing
/// named a displaced check, which lost the round's 23 minutes and every verdict in it. The hub
/// keeps the evidence and asks the verifier that lists the check's family to list again; the
/// verifier's next round learns the check when it begins.
#[test]
fn a_displaced_check_no_listing_named_is_asked_for_again() {
    let mut conn = hub::open_in_memory().unwrap();
    setup(&conn);
    let witness: ignite_core::ids::CheckName = "unit:displaced".parse().unwrap();
    super::super::super::accept_catches(&conn, &sha("bbbb"), std::slice::from_ref(&witness), NOW)
        .unwrap();
    let train = send(&mut conn, &linux(), poll(Os::Linux, "aaaa", &["bbbb"]), NOW).unwrap();
    let pin = train.status.active.unwrap().pin;
    let cut = intent(&mut conn, &pin, Operation::Cut, None, "bbbb", NOW);
    send(&mut conn, &linux(), observe(&cut), NOW).unwrap();
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let linux_pass = passing(&conn, &lease, Os::Linux, vec![key("unit:check", Os::Linux)]);
    send(&mut conn, &linux(), evidence(&lease, linux_pass), NOW).unwrap();
    let lease = claim(&mut conn, &mac(), &pin, Operation::Verify(Os::Macos), NOW);
    let mac_pass = passing(
        &conn,
        &lease,
        Os::Macos,
        vec![key("other:check", Os::Macos)],
    );
    let reply = send(&mut conn, &mac(), evidence(&lease, mac_pass), NOW).unwrap();
    assert_eq!(reply.status.active.unwrap().phase, Phase::Verifying);
    assert_eq!(stored(&conn, &pin, Os::Macos).passed.len(), 1);
    // macOS lists no check of the family, so it stays complete; Linux lists again.
    let refused = send(
        &mut conn,
        &mac(),
        Action::Claim {
            pin: pin.clone(),
            operation: Operation::Verify(Os::Macos),
        },
        NOW,
    )
    .unwrap_err();
    assert!(refused.to_string().contains("completed"), "{refused}");
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let begin = Action::Verify {
        lease: lease.clone(),
        request: Box::new(Command::Begin {
            platform: Os::Linux,
            commit: pin.head.clone(),
        }),
    };
    let reply = apply_by(&mut conn, &linux(), &command(begin), NOW).unwrap();
    assert_eq!(reply.displaced_catches, Some([witness.clone()].into()));
    let listed = vec![
        key("unit:check", Os::Linux),
        key("unit:displaced", Os::Linux),
    ];
    let linux_pass = passing(&conn, &lease, Os::Linux, listed);
    let reply = send(&mut conn, &linux(), evidence(&lease, linux_pass), NOW).unwrap();
    assert_eq!(reply.status.active.unwrap().phase, Phase::Promoting);
}

/// On December 17 a broken pipe lost a whole macOS evidence post. Evidence in parts survives:
/// the hub keeps each part it receives, takes a part sent twice, and handles the evidence once
/// it holds every part.
#[test]
fn evidence_in_parts_is_handled_once_every_part_arrives() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let keys = (0..40)
        .map(|i| key(&format!("unit:check{i}"), Os::Linux))
        .collect();
    let upload = Upload {
        evidence: passing(&conn, &lease, Os::Linux, keys),
        relisted: false,
    };
    let parts = upload.parts(600);
    let count = parts.len() as u32;
    assert!(count > 3, "{count}");
    let part = |conn: &mut Connection, index: usize| {
        send(
            conn,
            &linux(),
            Action::EvidencePart {
                lease: lease.clone(),
                part: parts[index].clone(),
            },
            NOW,
        )
        .unwrap()
    };
    assert_eq!(part(&mut conn, 0).evidence_parts, vec![0]);
    assert_eq!(part(&mut conn, 2).evidence_parts, vec![0, 2]);
    // A part sent again after its reply was lost changes nothing.
    assert_eq!(part(&mut conn, 2).evidence_parts, vec![0, 2]);
    assert!(train::evidence(&conn, &pin).unwrap().is_empty());
    for index in 3..parts.len() {
        part(&mut conn, index);
    }
    assert!(train::evidence(&conn, &pin).unwrap().is_empty());
    let done = part(&mut conn, 1);
    assert!(done.evidence_parts.is_empty());
    assert_eq!(stored(&conn, &pin, Os::Linux), upload.evidence);
    let left: i64 = conn
        .query_row("SELECT count(*) FROM train_evidence_parts", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(left, 0);
}

/// A verifier that stops before it has listed anything sends back the evidence the hub gave it,
/// which has no deferred keys. That must not empty the list the generation really deferred.
#[test]
fn deferred_keys_are_kept_apart_and_outlast_a_report_without_them() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let [run, later, last] =
        ["unit:run", "unit:later", "unit:last"].map(|check| key(check, Os::Linux));
    let deferred = |conn: &Connection| {
        assert!(stored(conn, &pin, Os::Linux).deferred.is_empty());
        let mut reports = train::evidence_with_deferred(conn, &pin).unwrap();
        reports.remove(0).deferred
    };
    let mut report = passing(&conn, &lease, Os::Linux, vec![run.clone()]);
    report.listing_complete = false;
    report.deferred = vec![later.clone(), last.clone()];
    send(&mut conn, &linux(), evidence(&lease, report.clone()), NOW).unwrap();
    assert_eq!(deferred(&conn), [later.clone(), last.clone()]);

    report.deferred.clear();
    send(&mut conn, &linux(), evidence(&lease, report.clone()), NOW).unwrap();
    assert_eq!(deferred(&conn), [later.clone(), last.clone()]);

    // A key the verifier has since required is no longer deferred.
    report.required.push(later.clone());
    report.passed.push(later);
    send(&mut conn, &linux(), evidence(&lease, report), NOW).unwrap();
    assert_eq!(deferred(&conn), [last]);
}

/// A family whose listing command fails on the train head leaves `listing_complete` false so
/// the train cannot promote, while recording it in `failed_listings` lets the generation settle
/// for a repair instead of waiting until the deadline.
#[test]
fn failed_listings_count_as_answered_for_repair_but_not_complete() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let run = key("unit:run", Os::Linux);
    let mut report = passing(&conn, &lease, Os::Linux, vec![run]);
    report.listing_complete = false;
    assert!(!train::settled::answered(&report));
    assert!(!train::settled::complete(&report));

    report.failed_listings = vec!["other:listing".parse().unwrap()];
    assert!(train::settled::answered(&report));
    assert!(!train::settled::complete(&report));

    send(&mut conn, &linux(), evidence(&lease, report.clone()), NOW).unwrap();
    assert_eq!(
        stored(&conn, &pin, Os::Linux).failed_listings,
        report.failed_listings
    );
}

#[test]
fn full_validation_replaces_sampled_evidence_and_refuses_deferred_checks() {
    let mut conn = hub::open_in_memory().unwrap();
    let old = start(&mut conn);
    let mut published = policy(&conn).unwrap().unwrap();
    published.full_train = true;
    publish(&conn, &published).unwrap();
    let pin = train::status(&conn).unwrap().active.unwrap().pin;
    assert_eq!(pin.generation, old.generation + 1);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let mut sampled = passing(&conn, &lease, Os::Linux, vec![key("unit:cheap", Os::Linux)]);
    sampled.deferred.push(key("unit:expensive", Os::Linux));
    let error = send(&mut conn, &linux(), evidence(&lease, sampled), NOW).unwrap_err();
    assert!(error.to_string().contains("full validation"), "{error}");
    assert_eq!(
        train::status(&conn).unwrap().active.unwrap().phase,
        Phase::Verifying
    );
}

/// Release train 52 restarted with every check required when full validation was published 41
/// minutes after its cut. A longer verification now waits, and a shorter one still applies.
#[test]
fn a_longer_verification_leaves_the_active_train_alone_and_a_shorter_one_applies() {
    let mut conn = hub::open_in_memory().unwrap();
    setup(&conn);
    let with = |verify_minutes, deadline_minutes| {
        policy(&conn).unwrap().unwrap().with_budget(Budget {
            verify_minutes,
            deadline_minutes,
        })
    };
    let (sampled, full, shorter) = (with(30, 150), with(0, 0), with(10, 150));
    assert!(full.full_train);
    publish(&conn, &sampled).unwrap();
    let pin = start_ready(&mut conn);
    let budget = |conn: &Connection| policy(conn).unwrap().unwrap().budget().unwrap();
    let told = |conn: &mut Connection| {
        apply_by(conn, &linux(), &Command::Recovery, NOW)
            .unwrap()
            .budget
    };
    assert_eq!(told(&mut conn), None);

    // A hub restart publishes the same policy again.
    for _ in 0..2 {
        publish(&conn, &full).unwrap();
        assert_eq!(train::status(&conn).unwrap().active.unwrap().pin, pin);
        assert_eq!(budget(&conn), sampled.budget().unwrap());
        assert_eq!(told(&mut conn), sampled.budget());
    }
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let mut partial = passing(&conn, &lease, Os::Linux, vec![key("unit:cheap", Os::Linux)]);
    partial.deferred.push(key("unit:expensive", Os::Linux));
    send(&mut conn, &linux(), evidence(&lease, partial), NOW).unwrap();

    publish(&conn, &shorter).unwrap();
    assert_eq!(budget(&conn), shorter.budget().unwrap());
    assert_eq!(told(&mut conn), None);
    assert_eq!(train::status(&conn).unwrap().active.unwrap().pin, pin);
}
