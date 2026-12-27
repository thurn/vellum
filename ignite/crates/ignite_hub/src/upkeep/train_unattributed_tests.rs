//! The 30-minute repair window, and what upkeep does at its end with a failure that no landing
//! could be attributed to.

use ignite_core::config::{Candidate, Os, Rules};
use ignite_core::fakes::FakeClock;
use ignite_core::ids::{InputHash, TicketId};
use ignite_core::protocol::emergency::{EmergencyHeard, HeardFrom};
use ignite_core::protocol::hub::{CheckState, ResultKey};
use ignite_core::protocol::tickets::{JUSTICIAR_LABEL, LandedWork, Status};
use ignite_core::tipround::shared::train::{
    Action, Append, Evidence, Lease, Mutation, Operation as TrainOperation, Phase, Pin, Record,
    Request, Settings, VERSION, sealed,
};
use ignite_core::tipround::shared::{Command, Policy};
use ignite_core::traits::Clock;
use ignite_store::hub::check_state::{self, Switch};
use ignite_store::hub::train::switch_offs;
use ignite_store::hub::{candidate_round, open_in_memory, tickets, train};
use rusqlite::Connection;

use super::super::train_repairs::tests::{attribute, lease, register, setup_on, sha, write};
use crate::routes::dispatch::SAVED_BRANCH;
use crate::routes::dispatch::tests::{claim, claim_reserved, free, post, release, share_providers};
use crate::upkeep::Upkeep;
use crate::upkeep::freeze_holds::HOLD_TICKET;
use crate::upkeep::invalid_checks::review;
use crate::upkeep::tests::{check_state as state_of, list_check, start};

const WINDOW: f64 = 30.0 * 60.0;

fn policy_hash() -> InputHash {
    "d".repeat(64).parse().unwrap()
}

/// A hub whose published policy has the live train settings, and a train with one landing
/// group, `bbbb`, verified by the Linux host `m-1`.
fn hub(clock: &FakeClock) -> (Connection, Record, ignite_core::ids::TicketId) {
    hub_with_deadline(clock, 0)
}

/// [`hub`] with `[train] deadline_minutes = deadline`, cut at `clock.now()`.
fn hub_with_deadline(
    clock: &FakeClock,
    deadline: u32,
) -> (Connection, Record, ignite_core::ids::TicketId) {
    let conn = open_in_memory().unwrap();
    register(&conn, "m-1", clock.now());
    conn.execute("UPDATE machines SET train_version=?1", [VERSION])
        .unwrap();
    candidate_round::publish(
        &conn,
        &Policy {
            candidate: Candidate {
                enabled: true,
                canonical_hosts: [(Os::Linux, "m-1".into())].into(),
                ..Candidate::default()
            },
            train_version: Some(VERSION),
            train: Some(Settings {
                reference: "refs/builds/cut".into(),
                interval_hours: 6,
                defer_after_minutes: 30,
                switch_off_unattributed: true,
                repair_after_verdicts: false,
                repair_silent_minutes: 0,
                deadline_minutes: deadline,
                helpers: Vec::new(),
            }),
            ..Policy::default()
        },
    )
    .unwrap();
    setup_on(conn, clock.now())
}

fn key(name: &str, pin: &Pin) -> ResultKey {
    ResultKey {
        check: name.parse().unwrap(),
        hash: format!("{:064x}", pin.generation).parse().unwrap(),
        platform: Some(Os::Linux),
    }
}

/// Linux reports `passed` and `failed` at `pin` with a complete listing, and returns its lease.
fn report(
    conn: &mut Connection,
    pin: &Pin,
    passed: &[&str],
    failed: &[&str],
    clock: &FakeClock,
) -> Lease {
    let passed: Vec<_> = passed.iter().map(|name| key(name, pin)).collect();
    let failed: Vec<_> = failed.iter().map(|name| key(name, pin)).collect();
    write(conn, |tx| {
        let lease = lease(tx, pin, &TrainOperation::Verify(Os::Linux), clock.now())?;
        train::save_evidence(
            tx,
            &lease,
            &Evidence {
                pin: pin.clone(),
                platform: Os::Linux,
                policy_hash: policy_hash(),
                listing_complete: true,
                required: passed.iter().chain(&failed).cloned().collect(),
                passed: passed.clone(),
                failed: failed.clone(),
                dropped_witnesses: Vec::new(),
                deferred: Vec::new(),
                incomplete: Vec::new(),
                failed_listings: Vec::new(),
                listing_failures: std::collections::BTreeMap::new(),
            },
            clock.now(),
        )?;
        Ok(lease)
    })
}

/// `unit:one` fails and `unit:two` passes at the train's head, the verifier moves the train to
/// repairing, and upkeep files the repair ticket for a failure without a confirmed landing.
fn fail_unattributed(conn: &mut Connection, train: &Record, clock: &FakeClock) -> String {
    list_check(conn, "unit:one");
    list_check(conn, "unit:two");
    let lease = report(conn, &train.pin, &["unit:two"], &["unit:one"], clock);
    write(conn, |tx| {
        train::set_phase(tx, &lease, Phase::Repairing, clock.now())
    });
    clock.advance(60.0);
    let filed = Upkeep::new(None)
        .unwrap()
        .pass(conn, clock.now())
        .unwrap()
        .tickets_filed;
    assert_eq!(filed.len(), 1, "{filed:?}");
    let owner = tickets::load(conn, &filed[0]).unwrap().unwrap();
    assert!(
        owner
            .title
            .ends_with("needs a repair for checks without a confirmed landing"),
        "{}",
        owner.title
    );
    owner.id.to_string()
}

fn active(conn: &Connection) -> Record {
    train::status(conn).unwrap().active.unwrap()
}

#[test]
fn an_attributed_failure_defers_its_landing_30_minutes_after_the_first_failure() {
    let clock = start();
    let first = clock.now();
    let (mut conn, train, original) = hub(&clock);
    let verifier = report(&mut conn, &train.pin, &[], &["unit:one"], &clock);
    assert_eq!(active(&conn).defer_at, Some(first.plus_seconds(WINDOW)));
    let failed = key("unit:one", &train.pin);
    let owner = attribute(&mut conn, &verifier, &failed, &original, first);
    write(&mut conn, |tx| {
        train::set_phase(tx, &verifier, Phase::Repairing, first)
    });

    let defer = |conn: &mut Connection, at| {
        let operation = TrainOperation::RevertTrain(sha("bbbb"));
        let lease = write(conn, |tx| lease(tx, &train.pin, &operation, at));
        let action = Action::Defer {
            mutation: Mutation {
                lease,
                operation,
                expected_ref: Some(train.pin.head.clone()),
                target: sha("cccc"),
            },
            sources: vec![sha("bbbb")],
            result: failed.clone(),
            owner: owner.parse().unwrap(),
        };
        let command = Command::Train(Box::new(Request {
            version: VERSION,
            action,
        }));
        candidate_round::apply_by(conn, &"m-1".parse().unwrap(), &command, at)
    };
    let early = defer(&mut conn, first.plus_seconds(WINDOW - 1.0)).unwrap_err();
    assert!(
        early.to_string().contains("window is still open"),
        "{early}"
    );
    let response = defer(&mut conn, first.plus_seconds(WINDOW))
        .unwrap()
        .train
        .unwrap();
    assert!(response.push_authorized);
}

/// Asserts that the open triage ticket of `unit` holds `unit:one` and names the train, the
/// failed result, the repair ticket and its diagnosis.
fn assert_restore_ticket(conn: &Connection, train: &Record, owner: &str) {
    let (holder, state): (String, String) = conn
        .query_row(
            "SELECT ticket, state FROM regressions WHERE check_name='unit:one'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(state, "open");
    let restore = tickets::load(conn, &holder).unwrap().unwrap();
    assert_eq!(restore.title, "Triage switched-off unit checks");
    assert_eq!(restore.status, Status::Open);
    let said: Vec<String> = conn
        .prepare("SELECT text FROM comments WHERE ticket = ?1 ORDER BY n")
        .unwrap()
        .query_map([&holder], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let said = said.join("\n");
    for text in [
        format!("Release train {}", train.pin.train.0),
        "`unit:one`: failed on linux".to_owned(),
        format!("repair ticket {owner}"),
        "The diagnosis recorded there".to_owned(),
        "the cause is a stale fixture".to_owned(),
    ] {
        assert!(said.contains(&text), "{text}: {said}");
    }
}

/// Linux reports partial or complete `evidence` at `pin` with explicit `required`, `passed` and
/// `failed` checks, and returns its lease.
fn report_partial(
    conn: &mut Connection,
    pin: &Pin,
    listing_complete: bool,
    required: &[&str],
    passed: &[&str],
    failed: &[&str],
    clock: &FakeClock,
) -> Lease {
    let required: Vec<_> = required.iter().map(|name| key(name, pin)).collect();
    let passed: Vec<_> = passed.iter().map(|name| key(name, pin)).collect();
    let failed: Vec<_> = failed.iter().map(|name| key(name, pin)).collect();
    write(conn, |tx| {
        let lease = lease(tx, pin, &TrainOperation::Verify(Os::Linux), clock.now())?;
        train::save_evidence(
            tx,
            &lease,
            &Evidence {
                pin: pin.clone(),
                platform: Os::Linux,
                policy_hash: policy_hash(),
                listing_complete,
                required,
                passed,
                failed,
                dropped_witnesses: Vec::new(),
                deferred: Vec::new(),
                incomplete: Vec::new(),
                failed_listings: Vec::new(),
                listing_failures: std::collections::BTreeMap::new(),
            },
            clock.now(),
        )?;
        Ok(lease)
    })
}

fn triage_holder(conn: &Connection, check: &str) -> (String, String) {
    conn.query_row(
        "SELECT ticket, state FROM regressions WHERE check_name = ?1",
        [check],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .unwrap()
}

fn next_linux(conn: &mut Connection, session: &str, clock: &FakeClock) -> serde_json::Value {
    let mut body = free("m-1", &[session]);
    body["os"] = serde_json::json!("linux");
    let (status, offer) = post(conn, "/next", &body, clock.now());
    assert_eq!(status, 200, "{offer}");
    offer
}

fn advance_to_gen2_after_window(
    conn: &mut Connection,
    train: &Record,
    upkeep: &mut Upkeep,
    clock: &FakeClock,
) -> Record {
    let gen1 = report(
        conn,
        &train.pin,
        &["unit:pending"],
        &["unit:earlier"],
        clock,
    );
    write(conn, |tx| {
        train::set_phase(tx, &gen1, Phase::Repairing, clock.now())
    });
    clock.advance(60.0);
    upkeep.pass(conn, clock.now()).unwrap();
    clock.advance(WINDOW);
    register(conn, "m-1", clock.now());
    upkeep.pass(conn, clock.now()).unwrap();
    let gen2 = active(conn);
    assert_eq!(
        (gen2.pin.generation, gen2.phase),
        (train.pin.generation + 1, Phase::Verifying)
    );
    let (unit_triage, _) = triage_holder(conn, "unit:earlier");
    claim_on(conn, &unit_triage, "m-1", "local_unit", clock);
    gen2
}

fn assert_relisted_generation_stays_clean(
    conn: &mut Connection,
    gen2: &Record,
    corpus_owner: &str,
    holder: &str,
    upkeep: &mut Upkeep,
    clock: &FakeClock,
) {
    let verifier = report(
        conn,
        &gen2.pin,
        &["unit:pending"],
        &["corpus:cards_2006", "corpus:cards_2016"],
        clock,
    );
    write(conn, |tx| {
        train::set_phase(tx, &verifier, Phase::Repairing, clock.now())
    });
    clock.advance(60.0);
    register(conn, "m-1", clock.now());
    upkeep.pass(conn, clock.now()).unwrap();
    let recut = active(conn);
    assert_eq!(recut.pin.generation, gen2.pin.generation + 1);
    report(conn, &recut.pin, &["unit:pending"], &[], clock);
    clock.advance(60.0);
    register(conn, "m-1", clock.now());
    upkeep.pass(conn, clock.now()).unwrap();
    assert_eq!(active(conn).pin.generation, gen2.pin.generation + 1);
    assert_eq!(
        tickets::load(conn, corpus_owner).unwrap().unwrap().status,
        Status::Closed
    );
    assert_eq!(next_linux(conn, "local_2", clock), serde_json::Value::Null);
    assert_eq!(
        triage_holder(conn, "corpus:cards_2006"),
        (holder.to_owned(), "open".into())
    );
    assert_eq!(
        triage_holder(conn, "corpus:cards_2016"),
        (holder.to_owned(), "open".into())
    );
}

#[test]
fn same_family_failures_after_window_hand_off_to_single_triage_owner_immediately() {
    let clock = start();
    let (mut conn, train, _) = hub(&clock);
    share_providers(&mut conn, &["claude", "codex"]);
    for name in [
        "corpus:cards_2006",
        "corpus:cards_2016",
        "unit:earlier",
        "unit:pending",
    ] {
        list_check(&mut conn, name);
    }
    let mut upkeep = Upkeep::new(None).unwrap();
    let gen2 = advance_to_gen2_after_window(&mut conn, &train, &mut upkeep, &clock);

    // After the window has ended, two same-family failures arrive on generation 2 in a partial
    // verdict while `unit:pending` is still pending.
    report_partial(
        &mut conn,
        &gen2.pin,
        false,
        &["corpus:cards_2006", "corpus:cards_2016", "unit:pending"],
        &[],
        &["corpus:cards_2006", "corpus:cards_2016"],
        &clock,
    );
    upkeep.pass(&mut conn, clock.now()).unwrap();

    // Both checks switched off and handed off to one open triage ticket, while the unclaimed
    // repair ticket settled transactionally without waiting for another upkeep pass or listing.
    assert_eq!(state_of(&conn, "corpus:cards_2006"), "off");
    assert_eq!(state_of(&conn, "corpus:cards_2016"), "off");
    let (holder, state_a) = triage_holder(&conn, "corpus:cards_2006");
    assert_eq!(
        triage_holder(&conn, "corpus:cards_2016"),
        (holder.clone(), "open".into())
    );
    assert_eq!(state_a, "open");
    let corpus_owner = train::repairs::owners(&conn, train.pin.train)
        .unwrap()
        .into_iter()
        .find(|(_, r)| {
            r.evidence.iter().any(|s| {
                s.result
                    .as_ref()
                    .is_some_and(|k| k.check.as_str() == "corpus:cards_2006")
            })
        })
        .expect("a repair ticket was filed for the corpus failures")
        .0;
    let repair = tickets::load(&conn, corpus_owner.as_str())
        .unwrap()
        .unwrap();
    assert_eq!(repair.status, Status::Closed);
    assert!(
        repair
            .close_reason
            .as_deref()
            .is_some_and(|r| r.contains(&holder) && !r.contains("required verdicts")),
        "{:?}",
        repair.close_reason
    );

    // Between upkeep passes, dispatch offers only the triage ticket (a single patch owner).
    let offer = next_linux(&mut conn, "local_1", &clock);
    assert_eq!(offer["ticket"], holder);
    assert_eq!(
        post(
            &mut conn,
            "/claims",
            &claim_reserved(&offer, "local_1"),
            clock.now(),
        )
        .0,
        200
    );
    assert_eq!(
        next_linux(&mut conn, "local_2", &clock),
        serde_json::Value::Null
    );

    // Once verification finishes, relisting never reopens the repair or adds a duplicate fix.
    assert_relisted_generation_stays_clean(
        &mut conn,
        &gen2,
        corpus_owner.as_str(),
        &holder,
        &mut upkeep,
        &clock,
    );
}

#[test]
fn mixed_evidence_keeps_repair_open_for_unswitched_check_while_triage_owns_switched_check() {
    let clock = start();
    let (mut conn, train, _) = hub(&clock);
    share_providers(&mut conn, &["claude", "codex"]);
    conn.execute(
        "INSERT INTO check_fix_outcomes (close_seq, check_name, ticket, at, outcome, source)
         VALUES (10, 'unit:held', 'T-old', '2026-11-01T00:00:00Z', 'product', 'regression')",
        [],
    )
    .unwrap();
    list_check(&mut conn, "unit:one");
    list_check(&mut conn, "unit:held");
    let verifier = report(
        &mut conn,
        &train.pin,
        &[],
        &["unit:one", "unit:held"],
        &clock,
    );
    write(&mut conn, |tx| {
        train::set_phase(tx, &verifier, Phase::Repairing, clock.now())
    });
    let mut upkeep = Upkeep::new(None).unwrap();
    clock.advance(60.0);
    let owner = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed[0].clone();

    clock.advance(WINDOW);
    register(&conn, "m-1", clock.now());
    upkeep.pass(&mut conn, clock.now()).unwrap();

    assert_eq!(state_of(&conn, "unit:one"), "off");
    assert_eq!(state_of(&conn, "unit:held"), "on");
    assert_eq!(
        tickets::load(&conn, &owner).unwrap().unwrap().status,
        Status::Open,
        "a repair with an unswitched failure must retain ownership"
    );
    let (holder, state) = triage_holder(&conn, "unit:one");
    assert_eq!(state, "open");
    assert_ne!(holder, owner);
    assert_eq!(active(&conn).pin, train.pin);
}

#[test]
fn claimed_repair_with_saved_work_sequences_triage_and_hands_off_on_release() {
    let clock = start();
    let (mut conn, train, _) = hub(&clock);
    share_providers(&mut conn, &["claude", "codex"]);
    list_check(&mut conn, "unit:one");
    list_check(&mut conn, "unit:two");
    let verifier = report(
        &mut conn,
        &train.pin,
        &[],
        &["unit:one", "unit:two"],
        &clock,
    );
    write(&mut conn, |tx| {
        train::set_phase(tx, &verifier, Phase::Repairing, clock.now())
    });
    let mut upkeep = Upkeep::new(None).unwrap();
    clock.advance(60.0);
    let owner = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed[0].clone();

    // Claim the repair and record a saved fix branch on it (as after a release and reclaim).
    claim_on(&mut conn, &owner, "m-1", "local_1", &clock);
    let saved_branch = format!("refs/ignite/tickets/{owner}");
    conn.execute(
        "UPDATE tickets SET metadata = json_set(metadata, '$.saved_branch', ?1) WHERE id = ?2",
        [&saved_branch, &owner],
    )
    .unwrap();

    clock.advance(WINDOW);
    register(&conn, "m-1", clock.now());
    upkeep.pass(&mut conn, clock.now()).unwrap();

    assert_eq!(state_of(&conn, "unit:one"), "off");
    assert_eq!(state_of(&conn, "unit:two"), "off");
    let repair = tickets::load(&conn, &owner).unwrap().unwrap();
    assert_eq!(repair.status, Status::InProgress, "active claim preserved");
    assert_eq!(repair.metadata[SAVED_BRANCH], saved_branch);

    // The triage ticket holds the restoration obligation but is sequenced behind the claimed
    // repair and points to its saved fix branch, so dispatch does not start a concurrent patch.
    let (holder, state) = triage_holder(&conn, "unit:one");
    assert_eq!(
        triage_holder(&conn, "unit:two"),
        (holder.clone(), "open".into())
    );
    assert_eq!(state, "open");
    let triage = tickets::load(&conn, &holder).unwrap().unwrap();
    assert_eq!(triage.metadata[HOLD_TICKET], owner);
    assert!(triage.defer_until.is_some_and(|until| until > clock.now()));
    let comments: String = tickets::comments(&conn, &holder)
        .unwrap()
        .into_iter()
        .map(|c| c.text)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(comments.contains(&saved_branch), "{comments}");
    assert!(comments.contains(&owner), "{comments}");

    assert_eq!(
        next_linux(&mut conn, "local_2", &clock),
        serde_json::Value::Null,
        "triage must wait while repair is claimed"
    );

    // Another upkeep pass while still claimed keeps the active claim and sequencing intact.
    clock.advance(60.0);
    register(&conn, "m-1", clock.now());
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(
        tickets::load(&conn, &owner).unwrap().unwrap().status,
        Status::InProgress
    );
    assert_eq!(
        next_linux(&mut conn, "local_2", &clock),
        serde_json::Value::Null
    );

    // Releasing the repair with its saved fix lets upkeep close the repair (preserving its
    // saved branch) and immediately offer the triage ticket pointing to that saved fix.
    let mut rel = release(&owner, "local_1");
    rel["branch"] = serde_json::json!(saved_branch);
    assert_eq!(post(&mut conn, "/release", &rel, clock.now()).0, 200);
    clock.advance(60.0);
    register(&conn, "m-1", clock.now());
    upkeep.pass(&mut conn, clock.now()).unwrap();

    let closed_repair = tickets::load(&conn, &owner).unwrap().unwrap();
    assert_eq!(closed_repair.status, Status::Closed);
    assert_eq!(closed_repair.metadata[SAVED_BRANCH], saved_branch);
    let woken = tickets::load(&conn, &holder).unwrap().unwrap();
    assert_eq!(woken.defer_until, None);
    assert!(!woken.metadata.contains_key(HOLD_TICKET));
    assert_eq!(next_linux(&mut conn, "local_2", &clock)["ticket"], holder);
}

/// Switches `check` off with the candidate's actor and returns the checks the next weekly
/// deletion batch proposes.
fn weekly_proposals(conn: &mut Connection, check: &str, clock: &FakeClock) -> Vec<String> {
    list_check(conn, check);
    check_state::switch(
        conn,
        &Switch {
            check,
            state: CheckState::Off,
            actor: "candidate",
            machine: "m-1",
            note: "",
            ticket: None,
            at: clock.now(),
        },
    )
    .unwrap();
    let mut policy = candidate_round::policy(conn).unwrap().unwrap();
    policy.family_shares = true;
    candidate_round::publish(conn, &policy).unwrap();
    clock.advance(60.0);
    review(conn, &Rules::default(), clock.now()).unwrap();
    conn.prepare("SELECT check_name FROM deletion_batch ORDER BY check_name")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[test]
fn an_unattributed_check_with_no_product_catch_is_switched_off_and_the_train_promotes() {
    let clock = start();
    let (mut conn, train, _) = hub(&clock);
    let owner = fail_unattributed(&mut conn, &train, &clock);
    conn.execute(
        "UPDATE tickets SET notes='Diagnosis: the cause is a stale fixture.' WHERE id=?1",
        [&owner],
    )
    .unwrap();
    let mut upkeep = Upkeep::new(None).unwrap();

    // The window is still open: the check holds the train.
    clock.advance(WINDOW - 120.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(state_of(&conn, "unit:one"), "on");
    assert_eq!(active(&conn).pin, train.pin);

    clock.advance(60.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(state_of(&conn, "unit:one"), "off");
    let actor: String = conn
        .query_row(
            "SELECT actor FROM check_state_changes WHERE check_name='unit:one' AND state='off'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        actor, "train",
        "a train switches a check off to ship, not to delete it"
    );
    assert_restore_ticket(&conn, &train, &owner);
    let journal = switch_offs::entries(&conn, train.pin.train).unwrap();
    assert_eq!(journal.len(), 1);
    assert_eq!(journal[0].check.as_str(), "unit:one");
    assert_eq!(journal[0].pin, train.pin);
    assert_eq!(
        journal[0].ticket.as_ref().map(TicketId::as_str),
        Some(owner.as_str())
    );
    let (_, remedies) = train::entries(&conn, train.pin.train).unwrap();
    assert_eq!(remedies.len(), 1, "the new generation is journaled too");

    // The train verifies its head again without the switched-off check, and ships.
    let recut = active(&conn);
    assert_eq!(recut.phase, Phase::Verifying);
    assert_eq!(recut.pin.head, train.pin.head);
    assert_eq!(recut.pin.generation, train.pin.generation + 1);
    let verifier = report(&mut conn, &recut.pin, &["unit:two"], &[], &clock);
    let evidence = train::evidence(&conn, &recut.pin).unwrap();
    assert!(sealed(
        &recut.pin,
        &policy_hash(),
        [Os::Linux].into_iter(),
        &evidence
    ));
    write(&mut conn, |tx| {
        train::set_phase(tx, &verifier, Phase::Promoting, clock.now())
    });
    assert_eq!(active(&conn).phase, Phase::Promoting);

    // Later passes neither switch it again nor journal it twice.
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(
        switch_offs::entries(&conn, train.pin.train).unwrap().len(),
        1
    );

    // The weekly deletion batch proposes a check that a candidate switched off, but not the one
    // the train switched off.
    assert_eq!(
        weekly_proposals(&mut conn, "unit:three", &clock),
        ["unit:three"]
    );
}

/// The tickets in `filed` of fault category `release-train-stall`, by title.
fn stalls(conn: &Connection, filed: &[String]) -> Vec<String> {
    filed
        .iter()
        .filter_map(|id| tickets::load(conn, id).unwrap())
        .filter(|ticket| {
            ticket
                .metadata
                .get(crate::upkeep::filing::FAULT_KEY)
                .and_then(|fault| fault.get("category"))
                .is_some_and(|category| category == "release-train-stall")
        })
        .map(|ticket| ticket.title)
        .collect()
}

/// The comments upkeep left on `owner` that say its checks hold the train.
fn held_notices(conn: &Connection, owner: &str) -> Vec<String> {
    tickets::comments(conn, owner)
        .unwrap()
        .into_iter()
        .map(|comment| comment.text)
        .filter(|text| text.contains("holds the train until this ticket repairs"))
        .collect()
}

/// Upkeep used to file a separate `release-train-stall` ticket for these checks, which only
/// duplicated their open repair ticket. Now it tells the repair ticket once and files nothing.
#[test]
fn an_unattributed_check_with_a_product_catch_holds_the_train_and_tells_its_repair_ticket() {
    let clock = start();
    let (mut conn, train, _) = hub(&clock);
    conn.execute(
        "INSERT INTO check_fix_outcomes (close_seq, check_name, ticket, at, outcome, source)
         VALUES (10, 'unit:one', 'T-old', '2026-11-01T00:00:00Z', 'product', 'regression')",
        [],
    )
    .unwrap();
    let owner = fail_unattributed(&mut conn, &train, &clock);
    let mut upkeep = Upkeep::new(None).unwrap();
    clock.advance(WINDOW);
    let filed = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed;

    assert_eq!(state_of(&conn, "unit:one"), "on");
    assert!(
        switch_offs::entries(&conn, train.pin.train)
            .unwrap()
            .is_empty()
    );
    let held = active(&conn);
    assert_eq!(
        (held.phase, held.pin),
        (Phase::Repairing, train.pin.clone())
    );
    assert_eq!(stalls(&conn, &filed), Vec::<String>::new());
    let notices = held_notices(&conn, &owner);
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(notices[0].contains("`unit:one`"), "{}", notices[0]);

    // The repair ticket is told once, not again on every pass.
    clock.advance(60.0);
    let again = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed;
    assert_eq!(stalls(&conn, &again), Vec::<String>::new());
    assert_eq!(held_notices(&conn, &owner).len(), 1);
}

#[test]
fn a_failing_check_already_switched_off_gets_a_train_switch_off_and_keeps_its_switch() {
    let clock = start();
    let (mut conn, train, _) = hub(&clock);
    let owner = fail_unattributed(&mut conn, &train, &clock);
    check_state::switch(
        &conn,
        &Switch {
            check: "unit:one",
            state: CheckState::Off,
            actor: "person",
            machine: "m-1",
            note: "switched off by hand",
            ticket: None,
            at: clock.now(),
        },
    )
    .unwrap();
    clock.advance(WINDOW);
    let mut upkeep = Upkeep::new(None).unwrap();
    upkeep.pass(&mut conn, clock.now()).unwrap();

    let journal = switch_offs::entries(&conn, train.pin.train).unwrap();
    assert_eq!(journal.len(), 1, "{journal:?}");
    assert_eq!(journal[0].check.as_str(), "unit:one");
    assert_eq!(journal[0].result, key("unit:one", &train.pin));
    assert_eq!(
        journal[0].ticket.as_ref().map(TicketId::as_str),
        Some(owner.as_str())
    );
    let actor: String = conn
        .query_row(
            "SELECT actor FROM check_state_changes WHERE check_name='unit:one' \
             ORDER BY rowid DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(actor, "person", "the switch is left as the person set it");
    let recut = active(&conn);
    assert_eq!(recut.pin.generation, train.pin.generation + 1);

    clock.advance(60.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(
        switch_offs::entries(&conn, train.pin.train).unwrap().len(),
        1,
        "recorded once"
    );
}

#[test]
fn past_the_deadline_an_unattributed_failure_is_switched_off_without_waiting_for_the_window() {
    let clock = start();
    let (mut conn, train, _) = hub_with_deadline(&clock, 2);
    fail_unattributed(&mut conn, &train, &clock);
    assert_eq!(state_of(&conn, "unit:one"), "on", "before the deadline");
    let defer_at = active(&conn).defer_at.unwrap();

    clock.advance(60.0);
    Upkeep::new(None)
        .unwrap()
        .pass(&mut conn, clock.now())
        .unwrap();
    assert!(clock.now() < defer_at, "the repair window is still open");
    assert_eq!(state_of(&conn, "unit:one"), "off");
    assert_eq!(
        switch_offs::entries(&conn, train.pin.train).unwrap().len(),
        1
    );
    assert_eq!(active(&conn).pin.generation, train.pin.generation + 1);
}

#[test]
fn past_the_deadline_a_failure_with_a_product_catch_tells_its_repair_ticket() {
    let clock = start();
    let (mut conn, train, _) = hub_with_deadline(&clock, 2);
    conn.execute(
        "INSERT INTO check_fix_outcomes (close_seq, check_name, ticket, at, outcome, source)
         VALUES (10, 'unit:one', 'T-old', '2026-11-01T00:00:00Z', 'product', 'regression')",
        [],
    )
    .unwrap();
    let owner = fail_unattributed(&mut conn, &train, &clock);
    clock.advance(60.0);
    let mut upkeep = Upkeep::new(None).unwrap();
    let filed = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed;

    assert_eq!(state_of(&conn, "unit:one"), "on", "a product catch holds");
    assert_eq!(stalls(&conn, &filed), Vec::<String>::new());
    let notices = held_notices(&conn, &owner);
    assert_eq!(notices.len(), 1, "{notices:?}");
    for text in [
        "unit:one",
        "T-old",
        "was cut 0 h 2 min ago",
        "past its deadline",
    ] {
        assert!(notices[0].contains(text), "{text}: {}", notices[0]);
    }
    clock.advance(60.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(held_notices(&conn, &owner).len(), 1);
}

/// `check` fails at the head of a train two minutes from its deadline, attributed to the
/// original landing, and a worker on `m-1` holds its repair. Past the deadline the worker asks
/// the hub to append a repair that reruns every verdict, and the hub refuses it. Returns the
/// repair ticket.
fn refuse_attributed_repair(
    conn: &mut Connection,
    train: &Record,
    original: &TicketId,
    check: &str,
    clock: &FakeClock,
) -> String {
    list_check(conn, check);
    let verifier = report(conn, &train.pin, &[], &[check], clock);
    let failed = key(check, &train.pin);
    let owner = attribute(conn, &verifier, &failed, original, clock.now());
    write(conn, |tx| {
        train::set_phase(tx, &verifier, Phase::Repairing, clock.now())
    });
    claim_on(conn, &owner, "m-1", "local_1", clock);
    clock.advance(3.0 * 60.0);
    let train::repairs::Target::Active(target) =
        train::repairs::target(conn, &owner.parse().unwrap()).unwrap()
    else {
        panic!("the repair targets the train");
    };
    let request = Command::Train(Box::new(Request {
        version: VERSION,
        action: Action::Append(Box::new(Append {
            reference: "refs/builds/cut".into(),
            target,
            ticket: owner.parse().unwrap(),
            session: "local_1".parse().unwrap(),
            tree: "tree-01".parse().unwrap(),
            work: LandedWork {
                commits: vec![sha("cccc")],
                emergency_heard: Some(EmergencyHeard {
                    at: clock.now(),
                    from: HeardFrom::Hub,
                    emergency: None,
                }),
                ..LandedWork::default()
            },
            touched_families: Some([failed.check.family().to_owned()].into()),
        })),
    }));
    let refused = candidate_round::apply_by(conn, &"m-1".parse().unwrap(), &request, clock.now())
        .unwrap_err()
        .to_string();
    assert!(refused.contains("past its deadline"), "{refused}");
    owner
}

#[test]
fn a_refused_wide_repair_switches_off_an_attributed_failure() {
    let clock = start();
    let (mut conn, train, original) = hub_with_deadline(&clock, 2);
    let owner = refuse_attributed_repair(&mut conn, &train, &original, "unit:one", &clock);
    assert_eq!(state_of(&conn, "unit:one"), "on", "upkeep has not passed");

    Upkeep::new(None)
        .unwrap()
        .pass(&mut conn, clock.now())
        .unwrap();

    assert_eq!(state_of(&conn, "unit:one"), "off");
    assert_eq!(triage_holder(&conn, "unit:one").1, "open");
    assert_eq!(active(&conn).pin.generation, train.pin.generation + 1);
    let journal = switch_offs::entries(&conn, train.pin.train).unwrap();
    assert!(journal[0].reason.contains("too wide"), "{journal:?}");
    assert_eq!(
        journal[0].ticket.as_ref().map(TicketId::as_str),
        Some(owner.as_str())
    );
}

#[test]
fn a_refused_wide_repair_leaves_a_protected_check_and_a_product_catch_on() {
    for protected in [true, false] {
        let check = "unit:one";
        let clock = start();
        let (mut conn, train, original) = hub_with_deadline(&clock, 2);
        let owner = refuse_attributed_repair(&mut conn, &train, &original, check, &clock);
        // The refusal is on record. What keeps the check on appeared after it.
        if protected {
            let mut policy = candidate_round::policy(&conn).unwrap().unwrap();
            policy.protected = Some([check.to_owned()].into());
            candidate_round::publish(&conn, &policy).unwrap();
        } else {
            conn.execute(
                "INSERT INTO check_fix_outcomes (close_seq, check_name, ticket, at, outcome, source)
                 VALUES (10, 'unit:one', 'T-old', '2026-11-01T00:00:00Z', 'product', 'regression')",
                [],
            )
            .unwrap();
        }
        Upkeep::new(None)
            .unwrap()
            .pass(&mut conn, clock.now())
            .unwrap();
        assert_eq!(state_of(&conn, check), "on", "protected {protected}");
        assert_eq!(active(&conn).pin.generation, train.pin.generation);
        assert_eq!(held_notices(&conn, &owner), Vec::<String>::new());
    }
}

/// Release train 4 recut its head three times while its verifier kept listing the checks the
/// train had switched off, so each generation failed them again. Upkeep escalates the first
/// time a switched-off check fails in a later generation.
#[test]
fn a_check_failing_again_after_the_train_switched_it_off_escalates_at_once() {
    let clock = start();
    let (mut conn, train, _) = hub(&clock);
    fail_unattributed(&mut conn, &train, &clock);
    let mut upkeep = Upkeep::new(None).unwrap();
    clock.advance(WINDOW);
    let filed = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed;
    assert_eq!(state_of(&conn, "unit:one"), "off");
    let alarm = |conn: &Connection, filed: &[String]| {
        filed
            .iter()
            .filter_map(|id| tickets::load(conn, id).unwrap())
            .find(|t| {
                t.title
                    .ends_with("failed checks it had already switched off")
            })
    };
    assert!(
        alarm(&conn, &filed).is_none(),
        "the first switch-off is normal"
    );

    // The next generation lists the switched-off check anyway, and it fails again.
    let recut = active(&conn);
    assert_eq!(recut.pin.generation, train.pin.generation + 1);
    report(&mut conn, &recut.pin, &["unit:two"], &["unit:one"], &clock);
    clock.advance(60.0);
    let filed = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed;

    let escalation = alarm(&conn, &filed).expect("an escalation for the relisted check");
    assert!(
        escalation.labels.iter().any(|l| l == JUSTICIAR_LABEL),
        "{:?}",
        escalation.labels
    );
    for text in [
        "unit:one".to_owned(),
        format!("generation {}", recut.pin.generation),
        "a fault in Ignite".to_owned(),
    ] {
        assert!(
            escalation.body.contains(&text),
            "{text}: {}",
            escalation.body
        );
    }
}

/// On release train 8 two checks with product catches held generation 1, so it was never recut.
/// Each time a worker fixed the switched-off checks on `staging` and switched them back on, the
/// next pass saw their old failure in the same evidence, switched them off again and filed a new
/// triage ticket. A check the train already switched off stays settled for the whole train.
#[test]
fn a_check_switched_back_on_by_a_landing_the_train_lacks_is_not_switched_off_again() {
    let clock = start();
    let (mut conn, train, _) = hub(&clock);
    conn.execute(
        "INSERT INTO check_fix_outcomes (close_seq, check_name, ticket, at, outcome, source)
         VALUES (10, 'unit:held', 'T-old', '2026-11-01T00:00:00Z', 'product', 'regression')",
        [],
    )
    .unwrap();
    list_check(&mut conn, "unit:one");
    list_check(&mut conn, "unit:held");
    let lease = report(
        &mut conn,
        &train.pin,
        &[],
        &["unit:one", "unit:held"],
        &clock,
    );
    write(&mut conn, |tx| {
        train::set_phase(tx, &lease, Phase::Repairing, clock.now())
    });
    let mut upkeep = Upkeep::new(None).unwrap();
    clock.advance(60.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    clock.advance(WINDOW);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(state_of(&conn, "unit:one"), "off");
    assert_eq!(state_of(&conn, "unit:held"), "on");
    assert_eq!(
        active(&conn).pin,
        train.pin,
        "`unit:held` holds the generation"
    );
    let triage_tickets = |conn: &Connection| -> Vec<String> {
        conn.prepare("SELECT id FROM tickets WHERE title='Triage switched-off unit checks'")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let filed = triage_tickets(&conn);
    assert_eq!(filed.len(), 1, "{filed:?}");

    // A landing on `staging` fixes the test, switches it back on and closes the triage ticket.
    check_state::switch(
        &conn,
        &Switch {
            check: "unit:one",
            state: CheckState::On,
            actor: "landing",
            machine: "m-1",
            note: "its gate passed it",
            ticket: Some(&filed[0]),
            at: clock.now(),
        },
    )
    .unwrap();
    conn.execute(
        "UPDATE tickets SET status = 'closed', closed_at = ?1 WHERE id = ?2",
        [clock.now().to_string(), filed[0].clone()],
    )
    .unwrap();
    for _ in 0..3 {
        clock.advance(15.0 * 60.0);
        upkeep.pass(&mut conn, clock.now()).unwrap();
    }

    assert_eq!(
        state_of(&conn, "unit:one"),
        "on",
        "left as the landing set it"
    );
    assert_eq!(triage_tickets(&conn), filed, "no second triage ticket");
    assert_eq!(
        switch_offs::entries(&conn, train.pin.train).unwrap().len(),
        1
    );

    // Once the check that held the train is switched off too, the train verifies its head again,
    // and the check switched on at `staging` does not hold it.
    check_state::switch(
        &conn,
        &Switch {
            check: "unit:held",
            state: CheckState::Off,
            actor: "person",
            machine: "m-1",
            note: "switched off by hand",
            ticket: None,
            at: clock.now(),
        },
    )
    .unwrap();
    clock.advance(60.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(active(&conn).pin.generation, train.pin.generation + 1);
}

fn claim_on(conn: &mut Connection, id: &str, machine: &str, session: &str, clock: &FakeClock) {
    let mut body = claim(id, session);
    body["machine"] = serde_json::json!(machine);
    assert_eq!(post(conn, "/claims", &body, clock.now()).0, 200);
}

fn release_on(conn: &mut Connection, id: &str, machine: &str, session: &str, clock: &FakeClock) {
    let mut body = release(id, session);
    body["machine"] = serde_json::json!(machine);
    assert_eq!(post(conn, "/release", &body, clock.now()).0, 200);
}

#[test]
fn two_provisional_owners_settle_independently_through_switch_off_and_attribution() {
    let clock = start();
    let (mut conn, train, original) = hub(&clock);
    register(&conn, "m-2", clock.now());
    for name in ["unit:one", "pytest:x", "docs:z"] {
        list_check(&mut conn, name);
    }
    conn.execute(
        "INSERT INTO check_fix_outcomes (close_seq, check_name, ticket, at, outcome, source, remedy_ticket)
         VALUES (1, 'unit:one', 'T1', ?1, 'product', 'gate', 'T2')",
        [clock.now().to_string()],
    )
    .unwrap();

    // First failure opens `first` (claimed); another family opens `second` and a third overflows
    // onto unclaimed `second` with repeat sightings deduplicated.
    let mut upkeep = Upkeep::new(None).unwrap();
    report(&mut conn, &train.pin, &[], &["unit:one"], &clock);
    clock.advance(60.0);
    let first = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed[0].clone();
    claim_on(&mut conn, &first, "m-1", "local_1", &clock);

    let verifier = report(
        &mut conn,
        &train.pin,
        &[],
        &["unit:one", "pytest:x", "docs:z"],
        &clock,
    );
    write(&mut conn, |tx| {
        train::set_phase(tx, &verifier, Phase::Repairing, clock.now())
    });
    clock.advance(60.0);
    let second = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed[0].clone();
    assert_ne!(second, first);
    assert!(
        upkeep
            .pass(&mut conn, clock.now())
            .unwrap()
            .tickets_filed
            .is_empty()
    );
    claim_on(&mut conn, &second, "m-2", "local_2", &clock);

    // Window end: `pytest:x` and `docs:z` switch off under `second`, `unit:one` holds the train
    // and notifies `first`, and the train does not recut or promote prematurely.
    clock.advance(WINDOW);
    for host in ["m-1", "m-2"] {
        register(&conn, host, clock.now());
    }
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(state_of(&conn, "unit:one"), "on");
    assert_eq!(state_of(&conn, "pytest:x"), "off");
    assert_eq!(state_of(&conn, "docs:z"), "off");
    assert_eq!(active(&conn).pin, train.pin);
    assert_eq!(held_notices(&conn, &first).len(), 1);
    assert!(held_notices(&conn, &second).is_empty());
    let switched = switch_offs::entries(&conn, train.pin.train).unwrap();
    assert_eq!(switched.len(), 2);
    assert!(
        switched
            .iter()
            .all(|e| e.ticket.as_ref().map(TicketId::as_str) == Some(&second))
    );

    // While `second` is still claimed, its active claim is preserved; once released, the next
    // pass closes `second` (all checks switched off) while `first` stays open and promotes in
    // place when `unit:one` is attributed.
    clock.advance(60.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    let status_of = |c: &Connection, id: &str| tickets::load(c, id).unwrap().unwrap().status;
    assert_eq!(status_of(&conn, &second), Status::InProgress);
    assert_eq!(status_of(&conn, &first), Status::InProgress);
    release_on(&mut conn, &second, "m-2", "local_2", &clock);
    clock.advance(60.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(status_of(&conn, &second), Status::Closed);
    assert_eq!(status_of(&conn, &first), Status::InProgress);
    let attr_lease = write(&mut conn, |tx| {
        lease(
            tx,
            &train.pin,
            &TrainOperation::Attribute(Os::Linux),
            clock.now(),
        )
    });
    assert_eq!(
        attribute(
            &mut conn,
            &attr_lease,
            &key("unit:one", &train.pin),
            &original,
            clock.now()
        ),
        first
    );
    let owners = train::repairs::owners(&conn, train.pin.train).unwrap();
    assert_eq!(owners.len(), 2);
    let first_cause = &owners
        .iter()
        .find(|(id, _)| id.as_str() == first)
        .unwrap()
        .1
        .cause;
    assert!(matches!(
        first_cause,
        ignite_store::hub::train::repairs::Cause::Landing(_)
    ));
}
