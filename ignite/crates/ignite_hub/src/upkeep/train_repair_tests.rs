use super::*;
use crate::auth::Writer;
use crate::routes::{
    Request, checks,
    dispatch::tests::{claim, post},
};
use crate::upkeep::tests::{apply, create, start, ticket};
use ignite_core::config::Os;
use ignite_core::ids::{Commit, MachineId};
use ignite_core::protocol::hub::{
    FoundBy, MachineRegister, RegressionReport, TicketBrief, TrainRepairTarget,
};
use ignite_core::protocol::tickets::LandedWork;
use ignite_core::tipround::shared::train::{Lease, Mutation, Pin};
use ignite_core::traits::Clock;
use ignite_store::hub::open_in_memory;

pub(in crate::upkeep) fn sha(value: &str) -> Commit {
    value.parse().unwrap()
}

pub(in crate::upkeep) fn write<T>(
    conn: &mut Connection,
    action: impl FnOnce(&Transaction<'_>) -> Result<T>,
) -> T {
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    let value = action(&tx).unwrap();
    tx.commit().unwrap();
    value
}

pub(in crate::upkeep) fn lease(
    tx: &Transaction<'_>,
    pin: &Pin,
    op: &TrainOperation,
    now: Timestamp,
) -> Result<Lease> {
    train::claim(
        tx,
        pin,
        op,
        &"m-1".parse().unwrap(),
        now,
        now.plus_seconds(600.0),
    )
}

pub(in crate::upkeep) fn push(
    tx: &Transaction<'_>,
    pin: &Pin,
    operation: TrainOperation,
    expected: Option<Commit>,
    target: Commit,
    now: Timestamp,
) -> Result<()> {
    let mutation = Mutation {
        lease: lease(tx, pin, &operation, now)?,
        operation,
        expected_ref: expected,
        target,
    };
    assert_eq!(train::intent(tx, &mutation, now)?, train::Intent::New);
    assert_eq!(
        train::observe(
            tx,
            &mutation.lease,
            &mutation.id(),
            Some(&mutation.target),
            now
        )?,
        train::Completion::Finalized
    );
    Ok(())
}

fn setup(now: Timestamp) -> (Connection, Record, TicketId) {
    setup_on(open_in_memory().unwrap(), now)
}

/// Start a train in `conn` with one landing group, `bbbb`, whose ticket has closed.
pub(in crate::upkeep) fn setup_on(
    mut conn: Connection,
    now: Timestamp,
) -> (Connection, Record, TicketId) {
    let id = apply(
        &mut conn,
        vec![create("Original work", TicketType::Task, None, &[])],
        now,
    )
    .remove(0);
    set_columns(
        &conn,
        &id,
        "original-worker",
        &[(
            "landed",
            json!(LandedWork {
                commits: vec![sha("bbbb")],
                ..LandedWork::default()
            }),
        )],
        now,
    )
    .unwrap();
    apply(
        &mut conn,
        vec![Operation::Close {
            id: id.clone(),
            reason: "Landed".into(),
            include_ready: false,
        }],
        now,
    );
    let id: TicketId = id.parse().unwrap();
    let record = write(&mut conn, |tx| {
        let record = train::start(
            tx,
            &sha("aaaa"),
            now,
            &sha("bbbb"),
            &[LandingGroup {
                receipt: sha("bbbb"),
                commits: vec![sha("bbbb")],
                accepted_at: now,
                tickets: vec![(id.clone(), Some("acceptance".into()))],
                dependents: Vec::new(),
            }],
            now,
        )?;
        push(
            tx,
            &record.pin,
            TrainOperation::Cut,
            None,
            record.pin.head.clone(),
            now,
        )?;
        Ok(record)
    });
    (conn, record, id)
}

pub(in crate::upkeep) fn register(conn: &Connection, machine: &str, now: Timestamp) {
    fleet::register(
        conn,
        &MachineRegister {
            machine: machine.parse().unwrap(),
            name: machine.into(),
            os: Os::Linux,
            cores: 8,
            memory_mb: 16_000,
            families: Vec::new(),
            version: "test".into(),
        },
        now,
    )
    .unwrap();
}

pub(in crate::upkeep) fn verdicts(
    conn: &mut Connection,
    pin: &Pin,
    names: &[&str],
    pass: bool,
    now: Timestamp,
) -> (Lease, Vec<ResultKey>) {
    let keys: Vec<_> = names
        .iter()
        .map(|name| ResultKey {
            check: name.parse().unwrap(),
            hash: format!("{:064x}", pin.generation).parse().unwrap(),
            platform: Some(Os::Linux),
        })
        .collect();
    let lease = write(conn, |tx| {
        let lease = lease(tx, pin, &TrainOperation::Verify(Os::Linux), now)?;
        train::save_evidence(
            tx,
            &lease,
            &Evidence {
                pin: pin.clone(),
                platform: Os::Linux,
                policy_hash: "d".repeat(64).parse().unwrap(),
                listing_complete: true,
                required: keys.clone(),
                passed: if pass { keys.clone() } else { Vec::new() },
                failed: if pass { Vec::new() } else { keys.clone() },
                dropped_witnesses: Vec::new(),
                deferred: Vec::new(),
                incomplete: Vec::new(),
                failed_listings: Vec::new(),
                listing_failures: std::collections::BTreeMap::new(),
            },
            now,
        )?;
        Ok(lease)
    });
    (lease, keys)
}

pub(in crate::upkeep) fn report(
    lease: &Lease,
    result: &ResultKey,
    original: &TicketId,
) -> RegressionReport {
    RegressionReport {
        check: result.check.clone(),
        first_bad: sha("bbbb"),
        last_good: sha("aaaa"),
        caused_by: Some(original.clone()),
        output: "The assertion failed.".into(),
        suspects: Vec::new(),
        platform: result.platform,
        search: Some(ignite_core::tipround::CulpritSearch::Bisected { runs: 2 }),
        found_by: FoundBy::TipVerification,
        detected_at: Some(lease.pin.head.clone()),
    }
}

pub(in crate::upkeep) fn file_report(
    conn: &mut Connection,
    path: &str,
    body: &impl serde::Serialize,
    machine: &str,
    now: Timestamp,
) -> (u16, Value) {
    let request = Request {
        method: "POST".into(),
        path: path.into(),
        query: Vec::new(),
        writer: Some(Writer {
            machine: MachineId::new(machine).unwrap(),
            actor: "verifier".into(),
        }),
        body: serde_json::to_vec(body).unwrap(),
        headers: Vec::new(),
    };
    let reply = checks::handle(conn, &request, now).unwrap();
    (reply.status, serde_json::from_slice(&reply.body).unwrap())
}

pub(in crate::upkeep) fn attribute(
    conn: &mut Connection,
    lease: &Lease,
    result: &ResultKey,
    original: &TicketId,
    now: Timestamp,
) -> String {
    let payload = TrainRegression {
        lease: lease.clone(),
        failure: TrainFailure::Check {
            result: result.clone(),
            report: Box::new(report(lease, result, original)),
        },
    };
    let wrong_machine = file_report(conn, "/regressions/train", &payload, "m-2", now);
    assert_eq!(wrong_machine.0, 409, "{}", wrong_machine.1);
    let (status, reply) = file_report(conn, "/regressions/train", &payload, "m-1", now);
    assert_eq!(status, 200, "{reply}");
    reply["ticket"].as_str().unwrap().into()
}

#[test]
fn train_failures_share_the_confirmed_landing_owner_and_leave_staging_regressions_separate() {
    let clock = start();
    let (mut conn, train, original) = setup(clock.now());
    let mut upkeep = crate::upkeep::Upkeep::new(None).unwrap();
    let (lease, keys) = verdicts(
        &mut conn,
        &train.pin,
        &["unit:one", "unit:two"],
        false,
        clock.now(),
    );
    clock.advance(60.0);
    let filed = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed;
    assert_eq!(filed.len(), 1);
    let attribution = write(&mut conn, |tx| {
        train::set_phase(tx, &lease, Phase::Repairing, clock.now())?;
        self::lease(
            tx,
            &train.pin,
            &TrainOperation::Attribute(Os::Linux),
            clock.now(),
        )
    });
    let owner = attribute(&mut conn, &attribution, &keys[0], &original, clock.now());
    assert_ne!(owner, filed[0]);
    assert_eq!(
        attribute(&mut conn, &attribution, &keys[1], &original, clock.now()),
        owner
    );
    assert_eq!(
        attribute(&mut conn, &attribution, &keys[0], &original, clock.now()),
        owner
    );
    assert_eq!(ticket(&conn, &filed[0]).status, Status::Closed);
    assert!(
        upkeep
            .pass(&mut conn, clock.now())
            .unwrap()
            .tickets_filed
            .is_empty()
    );

    let loaded = ticket(&conn, &owner);
    assert_eq!(loaded.priority, 0);
    // The ticket names the checks to run by hand, then says to land and what the landing runs.
    let steps = [
        "unit:one, unit:two",
        "run only the checks that hold the train: `ignite test <names>`",
        "run `ignite land` at once",
        "Its gate runs the builds, lints and formatting",
    ]
    .map(|step| {
        let at = loaded.body.find(step);
        at.unwrap_or_else(|| panic!("{step}: {}", loaded.body))
    });
    assert!(steps.is_sorted(), "{}", loaded.body);
    let context = &loaded.metadata["release_train"];
    assert_eq!(context["base"], "aaaa");
    assert_eq!(
        context["repair"]["original_authors"][original.as_str()],
        "original-worker"
    );
    assert_eq!(context["repair"]["landing"]["tickets"][0][1], "acceptance");
    assert_eq!(context["repair"]["evidence"].as_array().unwrap().len(), 4);

    // Staging can still report the same SHA and check under its own owner.
    let (status, reply) = file_report(
        &mut conn,
        "/regressions",
        &report(&lease, &keys[0], &original),
        "m-1",
        clock.now(),
    );
    assert_eq!(status, 200, "{reply}");
    let staging = reply["ticket"].as_str().unwrap();
    assert_ne!(staging, owner);
    let (status, brief) = post(
        &mut conn,
        "/claims",
        &claim(staging, "local_staging"),
        clock.now(),
    );
    assert_eq!(status, 200, "{brief}");
    assert!(!brief.as_object().unwrap().contains_key("repair_target"));
}

#[test]
fn train_repair_reassignment_keeps_owner_and_deadline_on_the_new_head() {
    let clock = start();
    let first = clock.now();
    let (mut conn, train, original) = setup(first);
    register(&conn, "m-1", first);
    let (lease, keys) = verdicts(&mut conn, &train.pin, &["unit:one"], false, first);
    let owner = attribute(&mut conn, &lease, &keys[0], &original, first);
    let (status, brief) = post(&mut conn, "/claims", &claim(&owner, "local_first"), first);
    assert_eq!(status, 200, "{brief}");
    let target = serde_json::from_value::<TicketBrief>(brief)
        .unwrap()
        .repair_target
        .unwrap();
    assert_eq!(target.pin, train.pin);
    assert_eq!(target.source, Some(sha("bbbb")));
    assert_eq!(target.defer_at, first.plus_seconds(7200.0));

    write(&mut conn, |tx| {
        train::set_phase(tx, &lease, Phase::Repairing, first)?;
        push(
            tx,
            &train.pin,
            TrainOperation::Repair(sha("bbbb")),
            Some(sha("bbbb")),
            sha("cccc"),
            first,
        )
    });
    let previous = TrainRegression {
        lease: lease.clone(),
        failure: TrainFailure::Check {
            result: keys[0].clone(),
            report: Box::new(report(&lease, &keys[0], &original)),
        },
    };
    assert_eq!(
        file_report(&mut conn, "/regressions/train", &previous, "m-1", first).0,
        409
    );
    clock.advance(ignite_store::hub::fleet_settings::ONLINE_SECONDS);
    // The hub gives the repair back only while another machine can take it.
    register(&conn, "m-2", clock.now());
    let changed = train::status(&conn).unwrap().active.unwrap();
    let (new_lease, keys) = verdicts(&mut conn, &changed.pin, &["unit:one"], false, clock.now());
    let mut upkeep = crate::upkeep::Upkeep::new(None).unwrap();
    upkeep.pass(&mut conn, clock.now()).unwrap();

    let requeued = ticket(&conn, &owner);
    assert_eq!(requeued.status, Status::Open);
    assert!(requeued.session.is_none());
    assert!(requeued.machine.is_none());
    let mut request = claim(&owner, "local_second");
    request["machine"] = json!("m-2");
    let (status, brief) = post(&mut conn, "/claims", &request, clock.now());
    assert_eq!(status, 200, "{brief}");
    assert_eq!(
        serde_json::from_value::<TicketBrief>(brief)
            .unwrap()
            .repair_target,
        Some(TrainRepairTarget {
            pin: changed.pin,
            source: None,
            defer_at: target.defer_at,
        })
    );
    assert_eq!(
        attribute(&mut conn, &new_lease, &keys[0], &original, clock.now()),
        owner
    );
    let (status, brief) = post(&mut conn, "/claims", &request, clock.now());
    assert_eq!(status, 200, "{brief}");
    assert_eq!(brief["repair_target"]["source"], "bbbb");
}

#[test]
fn train_infrastructure_retries_keep_an_owner_and_start_no_repair_window() {
    let clock = start();
    let (mut conn, train, _) = setup(clock.now());
    let lease = write(&mut conn, |tx| {
        lease(
            tx,
            &train.pin,
            &TrainOperation::Verify(Os::Linux),
            clock.now(),
        )
    });
    let payload = TrainRegression {
        lease,
        failure: TrainFailure::Infrastructure {
            detail: "The build disk is unavailable.".into(),
        },
    };
    let (status, first) = file_report(
        &mut conn,
        "/regressions/train",
        &payload,
        "m-1",
        clock.now(),
    );
    assert_eq!(status, 200, "{first}");
    clock.advance(60.0);
    let (_, repeated) = file_report(
        &mut conn,
        "/regressions/train",
        &payload,
        "m-1",
        clock.now(),
    );
    assert_eq!(first, repeated);
    assert_eq!(train::status(&conn).unwrap().active.unwrap().defer_at, None);
    let id = first["ticket"].as_str().unwrap();
    let (status, brief) = post(&mut conn, "/claims", &claim(id, "local_infra"), clock.now());
    assert_eq!(status, 200, "{brief}");
    assert!(!brief.as_object().unwrap().contains_key("repair_target"));

    verdicts(&mut conn, &train.pin, &["unit:one"], true, clock.now());
    crate::upkeep::Upkeep::new(None)
        .unwrap()
        .pass(&mut conn, clock.now())
        .unwrap();
    assert_eq!(ticket(&conn, id).status, Status::Closed);
    assert_eq!(
        train::status(&conn)
            .unwrap()
            .active
            .unwrap()
            .first_failure_at,
        None
    );
}

#[test]
fn a_staging_handoff_saves_the_original_author_and_notifies_a_dependent_once() {
    use crate::upkeep::reverted;
    use ignite_core::tipround::shared::train::{BranchDisposition, Disposition};

    let now = start().now();
    let (mut conn, train, original) = setup(now);
    register(&conn, "m-1", now);
    let dependent = apply(
        &mut conn,
        vec![create(
            "Consumer",
            TicketType::Task,
            None,
            &[original.as_str()],
        )],
        now,
    )
    .remove(0);
    let (status, brief) = post(
        &mut conn,
        "/claims",
        &claim(&dependent, "local_consumer"),
        now,
    );
    assert_eq!(status, 200, "{brief}");
    let (verifier, keys) = verdicts(&mut conn, &train.pin, &["unit:one"], false, now);
    let owner = attribute(&mut conn, &verifier, &keys[0], &original, now);
    write(&mut conn, |tx| {
        let decision = Disposition {
            pin: train.pin.clone(),
            source: sha("bbbb"),
            train: BranchDisposition::Removed(sha("cccc")),
            staging: BranchDisposition::Removed(sha("dddd")),
            owner: owner.parse().unwrap(),
            evidence: keys,
            verified_replacement: None,
        };
        let op = TrainOperation::Exclude(decision.source.clone());
        train::save_disposition(tx, &lease(tx, &train.pin, &op, now)?, &decision, true, now)
    });
    for _ in 0..2 {
        let mut tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        reverted::handoff(&mut tx, now).unwrap();
        tx.commit().unwrap();
    }
    assert_eq!(ticket(&conn, &owner).status, Status::Closed);
    assert_eq!(ticket(&conn, &dependent).metadata["tell"], 1);
    assert_eq!(tickets::comments(&conn, &dependent).unwrap().len(), 1);
    let (status, brief) = post(
        &mut conn,
        "/claims",
        &claim(original.as_str(), "local_repair"),
        now,
    );
    assert_eq!(status, 200, "{brief}");
    assert!(brief.get("repair_target").is_none());
    let saved = &brief["ticket"]["metadata"]["reverted"];
    assert_eq!(saved["authors"][original.as_str()], "original-worker");
    assert_eq!(saved["group"]["tickets"][0][1], "acceptance");
    assert_eq!(saved["landed"], json!(["bbbb"]));
    let landing = json!({"ticket": original, "machine": "m-1", "session": "local_repair",
        "work": {"commits":["eeee"], "files":["src/a.rs"], "note":"Repaired"},
        "restores_revert": true,
        "pressure":{"build_slots":6, "build_slots_free":6, "recovery_seconds":0,
        "queue_seconds":0,"outputs":[],"free_trees":[],"leased":{}}});
    let (status, reply) = post(&mut conn, "/landed", &landing, now);
    assert_eq!(status, 200, "{reply}");
    assert_eq!(train::exclusions(&conn).unwrap()[0].owner, original);
    let receipt: String = conn
        .query_row(
            "SELECT replacement FROM train_dispositions WHERE source='bbbb'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(receipt, "eeee");
    assert_eq!(
        train::groups(&conn, train.pin.train).unwrap()[0].commits,
        [sha("bbbb")]
    );
}

/// Past the deadline, a repair whose changed files touch the families of most of the generation's
/// verdicts would rerun them all, so the hub refuses it, unless the check it fixes has caught a
/// product defect before. Before the deadline, the same repair is accepted.
#[test]
fn a_repair_that_would_invalidate_most_cached_verdicts_is_refused_past_the_deadline() {
    use ignite_core::protocol::hub::TrainRepairTarget;
    use ignite_core::tipround::shared::Policy;
    use ignite_core::tipround::shared::train::{Append, Settings};

    let clock = start();
    let conn = open_in_memory().unwrap();
    register(&conn, "m-1", clock.now());
    conn.execute(
        "UPDATE machines SET train_version=?1",
        [ignite_core::tipround::shared::train::VERSION],
    )
    .unwrap();
    candidate_round::publish(
        &conn,
        &Policy {
            candidate: ignite_core::config::Candidate {
                enabled: true,
                canonical_hosts: [(Os::Linux, "m-1".into())].into(),
                ..ignite_core::config::Candidate::default()
            },
            train_version: Some(ignite_core::tipround::shared::train::VERSION),
            train: Some(Settings {
                reference: "refs/builds/cut".into(),
                interval_hours: 6,
                defer_after_minutes: 30,
                switch_off_unattributed: true,
                repair_after_verdicts: false,
                repair_silent_minutes: 0,
                deadline_minutes: 150,
                helpers: Vec::new(),
            }),
            ..Policy::default()
        },
    )
    .unwrap();
    let (mut conn, train, _) = setup_on(conn, clock.now());
    let mut keys = verdicts(
        &mut conn,
        &train.pin,
        &["ui:a", "ui:b", "ui:c", "unit:x"],
        true,
        clock.now(),
    )
    .1;
    let fixes = vec![keys.remove(3).check];
    let request = |families: &[&str]| Append {
        reference: "refs/builds/cut".into(),
        target: TrainRepairTarget {
            pin: train.pin.clone(),
            source: None,
            defer_at: clock.now(),
        },
        ticket: "T1".parse().unwrap(),
        session: "cli-claude-01234567".parse().unwrap(),
        tree: "tree-01".parse().unwrap(),
        work: LandedWork::default(),
        touched_families: Some(families.iter().map(|f| (*f).to_owned()).collect()),
    };
    let refuse = |conn: &Connection, families: &[&str], at| {
        train::deadline::refuse_wide_repair(conn, &train, &request(families), &fixes, at)
    };
    let before = clock.now().plus_seconds(149.0 * 60.0);
    let past = clock.now().plus_seconds(150.0 * 60.0);

    assert!(
        refuse(&conn, &["ui"], before).is_ok(),
        "before the deadline"
    );
    assert!(
        refuse(&conn, &["unit"], past).is_ok(),
        "one of four verdicts is not more than a quarter"
    );
    let refused = refuse(&conn, &["ui"], past).unwrap_err().to_string();
    for text in [
        "past its deadline",
        "3 of the generation's 4 verdicts",
        "switches the failure off",
        "unit:x",
    ] {
        assert!(refused.contains(text), "{text}: {refused}");
    }

    conn.execute(
        "INSERT INTO check_fix_outcomes (close_seq, check_name, ticket, at, outcome, source)
         VALUES (10, 'unit:x', 'T-old', '2026-11-01T00:00:00Z', 'product', 'regression')",
        [],
    )
    .unwrap();
    assert!(
        refuse(&conn, &["ui"], past).is_ok(),
        "a repair of a check with a product catch is accepted"
    );
}

#[test]
fn a_train_repair_ticket_closes_once_its_checks_are_switched_off_for_the_train() {
    use ignite_store::hub::train::switch_offs::{self, SwitchOff};

    let clock = start();
    let (mut conn, train, original) = setup(clock.now());
    let mut upkeep = crate::upkeep::Upkeep::new(None).unwrap();
    let (lease, keys) = verdicts(
        &mut conn,
        &train.pin,
        &["unit:one", "unit:two"],
        false,
        clock.now(),
    );
    let attribution = write(&mut conn, |tx| {
        train::set_phase(tx, &lease, Phase::Repairing, clock.now())?;
        self::lease(
            tx,
            &train.pin,
            &TrainOperation::Attribute(Os::Linux),
            clock.now(),
        )
    });
    let owner = attribute(&mut conn, &attribution, &keys[0], &original, clock.now());
    assert_eq!(
        attribute(&mut conn, &attribution, &keys[1], &original, clock.now()),
        owner
    );

    // Switching off one of two failing checks leaves the repair ticket open for the other.
    write(&mut conn, |tx| {
        switch_offs::record(
            tx,
            &SwitchOff {
                check: keys[0].check.clone(),
                result: keys[0].clone(),
                pin: train.pin.clone(),
                ticket: Some(owner.parse().unwrap()),
                reason: "switched off for the train".into(),
                at: clock.now(),
            },
        )
    });
    clock.advance(60.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(ticket(&conn, &owner).status, Status::Open);

    // Once the remaining check is also switched off, upkeep closes the repair ticket even though
    // neither switched-off check will ever appear in `evidence.passed`, and does not reopen it.
    write(&mut conn, |tx| {
        switch_offs::record(
            tx,
            &SwitchOff {
                check: keys[1].check.clone(),
                result: keys[1].clone(),
                pin: train.pin.clone(),
                ticket: Some(owner.parse().unwrap()),
                reason: "switched off for the train".into(),
                at: clock.now(),
            },
        )
    });
    clock.advance(60.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(ticket(&conn, &owner).status, Status::Closed);

    clock.advance(60.0);
    assert!(
        upkeep
            .pass(&mut conn, clock.now())
            .unwrap()
            .tickets_filed
            .is_empty()
    );
    assert_eq!(ticket(&conn, &owner).status, Status::Closed);
}

#[test]
fn a_failed_listing_files_a_train_repair_and_clears_when_listed() {
    let clock = start();
    let (mut conn, train, _) = setup(clock.now());
    let mut upkeep = crate::upkeep::Upkeep::new(None).unwrap();
    let policy: ignite_core::ids::InputHash = "c".repeat(64).parse().unwrap();
    let passed = ResultKey {
        check: "unit:ok".parse().unwrap(),
        hash: policy.clone(),
        platform: Some(Os::Linux),
    };
    let listing: CheckName = "other:listing".parse().unwrap();
    let save = |conn: &mut Connection, listing_complete: bool, failed_listings: Vec<CheckName>| {
        write(conn, |tx| {
            let lease = lease(
                tx,
                &train.pin,
                &TrainOperation::Verify(Os::Linux),
                clock.now(),
            )?;
            train::save_evidence(
                tx,
                &lease,
                &Evidence {
                    pin: train.pin.clone(),
                    platform: Os::Linux,
                    policy_hash: policy.clone(),
                    listing_complete,
                    required: vec![passed.clone()],
                    passed: vec![passed.clone()],
                    failed: Vec::new(),
                    dropped_witnesses: Vec::new(),
                    deferred: Vec::new(),
                    incomplete: Vec::new(),
                    listing_failures: failed_listings
                        .iter()
                        .map(|name| {
                            (
                                name.clone(),
                                ignite_core::tipround::shared::train::ListingFailure {
                                    output: "a recorded condition does not hold".into(),
                                    repeated: true,
                                },
                            )
                        })
                        .collect(),
                    failed_listings,
                },
                clock.now(),
            )
        });
    };

    save(&mut conn, false, vec![listing]);
    clock.advance(60.0);
    let filed = upkeep.pass(&mut conn, clock.now()).unwrap().tickets_filed;
    assert_eq!(filed.len(), 1);
    let owner = &filed[0];
    assert!(ticket(&conn, owner).body.contains("other:listing"));
    assert!(
        ticket(&conn, owner)
            .body
            .contains("a recorded condition does not hold")
    );

    save(&mut conn, true, Vec::new());
    clock.advance(60.0);
    upkeep.pass(&mut conn, clock.now()).unwrap();
    assert_eq!(ticket(&conn, owner).status, Status::Closed);
}
