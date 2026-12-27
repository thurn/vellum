use std::collections::BTreeMap;

use ignite_core::config::Os;
use ignite_core::ids::Commit;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::tipround::shared::{
    Policy,
    train::{
        BranchDisposition, Disposition, Evidence, LandingGroup, Lease, Mutation, Operation, Phase,
        Pin, Settings,
    },
};
use ignite_store::hub::train;
use rusqlite::{Transaction, TransactionBehavior};

use super::*;

fn at(clock: &str) -> Timestamp {
    format!("2026-11-17T{clock}Z").parse().unwrap()
}

fn sha(text: &str) -> Commit {
    text.parse().unwrap()
}

fn lease(tx: &Transaction<'_>, pin: &Pin, operation: &Operation, at: Timestamp) -> Lease {
    train::claim(
        tx,
        pin,
        operation,
        &"m-1".parse().unwrap(),
        at,
        at.plus_seconds(60.0),
    )
    .unwrap()
}

fn mutate(
    tx: &Transaction<'_>,
    pin: &Pin,
    operation: Operation,
    previous: Option<&str>,
    target: &str,
    at: Timestamp,
) {
    let intent = Mutation {
        lease: lease(tx, pin, &operation, at),
        operation,
        expected_ref: previous.map(sha),
        target: sha(target),
    };
    assert_eq!(train::intent(tx, &intent, at).unwrap(), train::Intent::New);
    assert_eq!(
        train::observe(tx, &intent.lease, &intent.id(), Some(&intent.target), at).unwrap(),
        train::Completion::Finalized
    );
}

fn member(receipt: &str, ticket: Option<(&str, &str)>) -> LandingGroup {
    LandingGroup {
        receipt: sha(receipt),
        accepted_at: at("07:15:00"),
        commits: vec![sha(receipt)],
        tickets: ticket
            .into_iter()
            .map(|(id, acceptance)| (id.parse().unwrap(), Some(acceptance.into())))
            .collect(),
        dependents: vec![],
    }
}

fn begin(
    tx: &Transaction<'_>,
    base: &str,
    cut: &str,
    groups: &[LandingGroup],
    time: Timestamp,
) -> Pin {
    let pin = train::start(tx, &sha(base), time, &sha(cut), groups, time)
        .unwrap()
        .pin;
    mutate(tx, &pin, Operation::Cut, None, cut, time);
    pin
}

fn change_phase(tx: &Transaction<'_>, pin: &Pin, phase: Phase, at: Timestamp) {
    let verify = lease(tx, pin, &Operation::Verify(Os::Linux), at);
    train::set_phase(tx, &verify, phase, at).unwrap();
}

fn decide(tx: &Transaction<'_>, decision: &Disposition, exclude: bool, at: Timestamp) {
    let op = Operation::Exclude(decision.source.clone());
    let lease = lease(tx, &decision.pin, &op, at);
    train::save_disposition(tx, &lease, decision, exclude, at).unwrap();
}

fn removed(pin: &Pin) -> Disposition {
    Disposition {
        pin: pin.clone(),
        source: sha("aaaa"),
        train: BranchDisposition::Removed(sha("cccc")),
        staging: BranchDisposition::Retained,
        owner: "TFIX".parse().unwrap(),
        evidence: vec![],
        verified_replacement: None,
    }
}

fn seed_current_train(conn: &mut Connection) {
    let cut = at("07:30:00");
    let changed = at("08:00:00");
    let mut policy = Policy {
        train: Some(Settings {
            reference: "refs/ignite/train".into(),
            interval_hours: 6,
            defer_after_minutes: 120,
            switch_off_unattributed: false,
            repair_after_verdicts: false,
            repair_silent_minutes: 0,
            deadline_minutes: 0,
            helpers: Vec::new(),
        }),
        ..Policy::default()
    };
    policy.candidate.canonical_hosts = BTreeMap::from([
        (Os::Linux, "verifier".into()),
        (Os::Macos, "other host".into()),
    ]);
    conn.execute(
        "INSERT INTO meta(key,value) VALUES ('candidate_policy',?1)",
        [serde_json::to_string(&policy).unwrap()],
    )
    .unwrap();
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    let pin = begin(
        &tx,
        "0000",
        "bbbb",
        &[member("aaaa", None), member("bbbb", None)],
        cut,
    );
    change_phase(&tx, &pin, Phase::Repairing, changed);
    mutate(
        &tx,
        &pin,
        Operation::RevertTrain(sha("aaaa")),
        Some("bbbb"),
        "cccc",
        changed,
    );
    let pin = train::status(&tx).unwrap().active.unwrap().pin;
    decide(&tx, &removed(&pin), true, changed);
    decide(
        &tx,
        &Disposition {
            pin: pin.clone(),
            source: sha("bbbb"),
            train: BranchDisposition::Applied(sha("bbbb")),
            staging: BranchDisposition::Adaptation("TADAPT".parse().unwrap()),
            owner: "TADAPT".parse().unwrap(),
            evidence: vec![],
            verified_replacement: None,
        },
        false,
        changed,
    );
    let verify = lease(&tx, &pin, &Operation::Verify(Os::Linux), changed);
    let key = ResultKey {
        check: "unit:missing".parse().unwrap(),
        hash: "a".repeat(64).parse().unwrap(),
        platform: Some(Os::Linux),
    };
    train::save_evidence(
        &tx,
        &verify,
        &Evidence {
            pin,
            platform: Os::Linux,
            policy_hash: "b".repeat(64).parse().unwrap(),
            listing_complete: true,
            required: vec![key],
            passed: vec![],
            failed: vec![],
            dropped_witnesses: vec![],
            deferred: Vec::new(),
            incomplete: Vec::new(),
            failed_listings: Vec::new(),
            listing_failures: std::collections::BTreeMap::new(),
        },
        changed,
    )
    .unwrap();
    train::pending_boundary(&tx, &verify, changed, changed).unwrap();
    tx.commit().unwrap();
}

#[test]
fn fleet_and_ledger_expose_branch_decisions_and_current_evidence() {
    let mut conn = hub::open_in_memory().unwrap();
    seed_current_train(&mut conn);
    let request = Request {
        method: "GET".into(),
        path: "/fleet".into(),
        query: vec![],
        writer: None,
        body: vec![],
        headers: vec![],
    };
    let fleet = crate::routes::fleet::handle(&mut conn, &request, now()).unwrap();
    assert_eq!(fleet.status, 200);
    let fleet: Value = serde_json::from_slice(&fleet.body).unwrap();
    let actual = &fleet["train"];
    assert_eq!(actual, &progress(&mut conn)["train"]);
    assert_eq!(actual["latest"]["cut"], "bbbb");
    assert_eq!(actual["latest"]["pin"]["head"], "cccc");
    assert_eq!(actual["latest"]["phase"], "verifying");
    assert_eq!(actual["wait_hours"], 4.5);
    assert_eq!(actual["pending_boundary"], json!(at("08:00:00")));
    assert_eq!(actual["next_boundary"], json!(at("14:00:00")));
    let missing = actual["missing_evidence"].as_array().unwrap();
    assert!(
        missing
            .iter()
            .any(|e| e["host"] == "other host" && e["listing_incomplete"] == true)
    );
    assert!(missing.iter().any(|e| e["host"] == "verifier"
        && e["without_verdict"] == 1
        && e["missing_examples"][0]["check"] == "unit:missing"));
    let decisions = &actual["dispositions"];
    assert_eq!(decisions[0]["owner"], "TFIX");
    assert_eq!(decisions[0]["train"], json!({"removed": "cccc"}));
    assert_eq!(decisions[0]["staging"], "retained");
    assert_eq!(decisions[0]["excluded"], true);
    assert_eq!(decisions[1]["staging"], json!({"adaptation": "TADAPT"}));
    let reply = ledger(&mut conn, "");
    let lines = lines(&reply, "progress").join("\n");
    assert!(lines.contains("6:00 AM Pacific"), "{lines}");
    assert!(
        lines.contains("Train removed by cccc. Staging retained."),
        "{lines}"
    );
    assert!(
        lines.contains("Staging awaiting adaptation TADAPT."),
        "{lines}"
    );
}

fn defer_and_ship(conn: &mut Connection) -> Disposition {
    let first_cut = at("08:00:00");
    let first_ship = at("09:00:00");
    let first = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    let pin = begin(
        &first,
        "abba",
        "bbbb",
        &[
            member("aaaa", Some(("TA", "behavior"))),
            member("bbbb", None),
        ],
        first_cut,
    );
    change_phase(&first, &pin, Phase::Repairing, first_cut);
    mutate(
        &first,
        &pin,
        Operation::RevertTrain(sha("aaaa")),
        Some("bbbb"),
        "cccc",
        first_cut,
    );
    let pin = train::status(&first).unwrap().active.unwrap().pin;
    let mut decision = removed(&pin);
    decide(&first, &decision, true, first_cut);
    change_phase(&first, &pin, Phase::Promoting, first_ship);
    mutate(
        &first,
        &pin,
        Operation::Promote,
        Some("abba"),
        "cccc",
        first_ship,
    );
    // Reconciliation may update staging's disposition after promotion.
    decision.staging = BranchDisposition::Applied(sha("eeee"));
    decide(&first, &decision, true, first_ship);
    mutate(
        &first,
        &pin,
        Operation::Reconcile,
        Some("eeee"),
        "ffff",
        first_ship,
    );
    first.commit().unwrap();

    // Even a historical list of reachable commits can include the undone SHA.
    promote(conn, "aaaa", "2026-11-17T09:00:00Z");
    conn.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at,product)
         VALUES ('aabb','cccc',?1,1)",
        [first_ship.to_string()],
    )
    .unwrap();
    hub::candidate_round::accept(conn, &sha("aabb"), at("09:30:00"), false).unwrap();
    decision
}

#[test]
fn deferred_credit_starts_with_verified_restoration_and_survives_reconciliation() {
    let mut conn = hub::open_in_memory().unwrap();
    delivered(&conn, "TA", "behavior", "aaaa", 60);
    delivered(&conn, "TH", "historical", "abba", 20);
    delivered(&conn, "TLATE", "waiting", "aabb", 30);
    promote(&conn, "abba", "2026-11-17T07:30:00Z");
    let mut decision = defer_and_ship(&mut conn);
    let pending = progress(&mut conn);
    assert_eq!(pending["accepted"], 1);
    assert_eq!(pending["product_commits"], 1);
    assert_eq!(pending["pending_acceptances"], 2);
    assert_eq!(pending["oldest_pending_hours"], 4.75);

    let second_cut = at("10:00:00");
    let second_ship = at("11:30:00");
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    let pin = begin(
        &tx,
        "cccc",
        "dddd",
        &[
            member("eeee", Some(("TPICK", "cherry-pick"))),
            member("ffff", Some(("TMERGE", "reconciliation"))),
            member("dddd", Some(("TA", "behavior"))),
        ],
        second_cut,
    );
    decision.pin = pin.clone();
    decision.verified_replacement = Some(sha("dddd"));
    decide(&tx, &decision, false, second_cut);
    change_phase(&tx, &pin, Phase::Promoting, second_ship);
    let promote_intent = Mutation {
        lease: lease(&tx, &pin, &Operation::Promote, second_ship),
        operation: Operation::Promote,
        expected_ref: Some(sha("cccc")),
        target: sha("dddd"),
    };
    assert_eq!(
        train::intent(&tx, &promote_intent, second_ship).unwrap(),
        train::Intent::New
    );
    assert_eq!(
        train::observe(
            &tx,
            &promote_intent.lease,
            &promote_intent.id(),
            Some(&sha("cccc")),
            second_ship
        )
        .unwrap(),
        train::Completion::Mismatch
    );
    tx.commit().unwrap();
    delivered(&conn, "TPICK", "cherry-pick", "eeee", 10);
    delivered(&conn, "TMERGE", "reconciliation", "ffff", 10);
    for copy in ["dddd", "eeee", "ffff"] {
        promote(&conn, copy, "2026-11-17T11:45:00Z");
    }
    conn.execute(
        "UPDATE tickets SET landed=?1 WHERE id='TA'",
        [json!({"commits":["eeee"]}).to_string()],
    )
    .unwrap();
    assert_eq!(progress(&mut conn)["accepted"], 1);
    assert_eq!(progress(&mut conn)["pending_acceptances"], 2);

    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    assert_eq!(
        train::observe(
            &tx,
            &promote_intent.lease,
            &promote_intent.id(),
            Some(&sha("dddd")),
            second_ship
        )
        .unwrap(),
        train::Completion::Finalized
    );
    mutate(
        &tx,
        &pin,
        Operation::Reconcile,
        Some("ffff"),
        "fffe",
        second_ship,
    );
    tx.commit().unwrap();
    let shipped = progress(&mut conn);
    assert_eq!(shipped["accepted"], 2);
    assert_eq!(shipped["frozen_minutes"], 80);
    assert_eq!(shipped["product_commits"], 2);
    assert_eq!(shipped["pending_acceptances"], 1);
    assert_eq!(shipped["oldest_pending_hours"], 2.5);
    let later = ledger(&mut conn, "hours=0.25");
    assert_eq!(part(&later, "progress")["data"]["accepted"], 0);
    assert_eq!(part(&later, "progress")["data"]["product_commits"], 0);
}
