use super::super::{accept, apply_by, policy, publish, status};
use super::*;
use crate::hub;
use ignite_core::config::Candidate;
use ignite_core::ids::Commit;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::protocol::promotion::VerifiedPrefix;
use ignite_core::tipround::shared::train::{Evidence, Lease, Mutation, Pin, Request, Settings};
use serde_json::json;

const NOW: Timestamp = Timestamp::EPOCH;

#[path = "train/evidence_tests.rs"]
mod evidence_tests;
#[path = "train/generations_tests.rs"]
mod generations_tests;
#[path = "train/portable_tests.rs"]
mod portable;
#[path = "train/relanded_tests.rs"]
mod relanded;
#[path = "train/slices_tests.rs"]
mod slices;
#[path = "train/switch_offs_tests.rs"]
mod switch_offs_tests;

fn sha(s: &str) -> Commit {
    s.parse().unwrap()
}
fn linux() -> MachineId {
    "m-a".parse().unwrap()
}
fn mac() -> MachineId {
    "m-b".parse().unwrap()
}

fn setup(conn: &Connection) {
    conn.execute(
        "INSERT INTO machines(id, name, os, cores, memory_mb, version, last_seen) VALUES
        ('m-a','a','linux',8,8192,'x',?1), ('m-b','b','macos',8,8192,'x',?1)",
        [NOW.to_string()],
    )
    .unwrap();
    conn.execute(
        "UPDATE machines SET train_version=?1",
        [ignite_core::tipround::shared::train::VERSION],
    )
    .unwrap();
    let policy = Policy {
        candidate: Candidate {
            enabled: true,
            canonical_hosts: [(Os::Linux, "a".into()), (Os::Macos, "b".into())].into(),
            ..Candidate::default()
        },
        train_version: Some(VERSION),
        train: Some(Settings {
            reference: "refs/builds/cut".into(),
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
    publish(conn, &policy).unwrap();
    accept(conn, &sha("bbbb"), NOW, false).unwrap();
}

fn command(action: Action) -> Command {
    Command::Train(Box::new(Request {
        version: VERSION,
        action,
    }))
}

fn send(
    conn: &mut Connection,
    writer: &MachineId,
    action: Action,
    now: Timestamp,
) -> Result<Response> {
    Ok(*apply_by(conn, writer, &command(action), now)?
        .train
        .unwrap())
}

fn poll(platform: Os, master: &str, history: &[&str]) -> Action {
    Action::Poll {
        platform,
        master: sha(master),
        staging: sha(history.last().copied().unwrap_or(master)),
        history: history.iter().map(|s| sha(s)).collect(),
        remote: Some(sha("bbbb")),
    }
}

fn claim(
    conn: &mut Connection,
    machine: &MachineId,
    pin: &Pin,
    operation: Operation,
    now: Timestamp,
) -> Lease {
    send(
        conn,
        machine,
        Action::Claim {
            pin: pin.clone(),
            operation,
        },
        now,
    )
    .unwrap()
    .lease
    .unwrap()
}

fn intent(
    conn: &mut Connection,
    pin: &Pin,
    operation: Operation,
    old: Option<&str>,
    target: &str,
    now: Timestamp,
) -> Mutation {
    let lease = claim(conn, &linux(), pin, operation.clone(), now);
    let mutation = Mutation {
        lease,
        operation,
        expected_ref: old.map(sha),
        target: sha(target),
    };
    let action = Action::Intent(mutation.clone());
    assert!(
        send(conn, &linux(), action.clone(), now)
            .unwrap()
            .push_authorized
    );
    assert!(!send(conn, &linux(), action, now).unwrap().push_authorized);
    mutation
}

fn observe(m: &Mutation) -> Action {
    Action::Observed {
        lease: m.lease.clone(),
        effect: m.id(),
        remote: Some(m.target.clone()),
    }
}

fn start(conn: &mut Connection) -> Pin {
    setup(conn);
    start_ready(conn)
}

/// Cuts a train on a hub that [`setup`] prepared.
fn start_ready(conn: &mut Connection) -> Pin {
    let train = send(conn, &linux(), poll(Os::Linux, "aaaa", &["bbbb"]), NOW).unwrap();
    let pin = train.status.active.unwrap().pin;
    let cut = intent(conn, &pin, Operation::Cut, None, "bbbb", NOW);
    let result = send(conn, &linux(), observe(&cut), NOW).unwrap();
    assert_eq!(result.status.active.unwrap().phase, Phase::Verifying);
    pin
}

fn report(conn: &Connection, lease: &Lease, platform: Os, pass: bool) -> Action {
    let key = ResultKey {
        check: "unit:check".parse().unwrap(),
        hash: "ac".repeat(32).parse().unwrap(),
        platform: Some(platform),
    };
    Action::Evidence {
        lease: lease.clone(),
        evidence: Evidence {
            pin: lease.pin.clone(),
            platform,
            policy_hash: policy(conn).unwrap().unwrap().train_hash(),
            listing_complete: true,
            required: vec![key.clone()],
            passed: if pass { vec![key.clone()] } else { vec![] },
            failed: if pass { vec![] } else { vec![key] },
            dropped_witnesses: vec![],
            deferred: Vec::new(),
            incomplete: Vec::new(),
            failed_listings: Vec::new(),
            listing_failures: std::collections::BTreeMap::new(),
        },
        relisted: false,
    }
}

#[test]
fn a_restarted_hub_keeps_one_cut_and_rejects_a_stale_pass() {
    let path =
        ignite_core::test_files::temp_dir().join(format!("train-round-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut conn = hub::open(&path).unwrap();
    let pin = start(&mut conn);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let stale = report(&conn, &lease, Os::Linux, true);
    accept(&conn, &sha("cccc"), NOW.plus_seconds(1.0), true).unwrap();
    drop(conn);
    let mut conn = hub::open(&path).unwrap();
    let later = lease.expires_at;
    let reply = apply_by(
        &mut conn,
        &mac(),
        &command(poll(Os::Macos, "aaaa", &["bbbb", "cccc"])),
        later,
    )
    .unwrap();
    assert_eq!(reply.selected, Some(pin.head.clone()));
    let train = reply.train.unwrap();
    assert_eq!(train.groups.len(), 1);
    assert_eq!(train.groups[0].receipt, pin.head);
    assert_eq!(status(&conn).unwrap().unwrap().waiting, 1);
    let current = claim(
        &mut conn,
        &linux(),
        &pin,
        Operation::Verify(Os::Linux),
        later,
    );
    assert_ne!(current.serial, lease.serial);
    assert!(send(&mut conn, &linux(), stale, later).is_err());
    let valid = report(&conn, &current, Os::Linux, true);
    assert!(send(&mut conn, &mac(), valid.clone(), later).is_err());
    assert!(train::evidence(&conn, &pin).unwrap().is_empty());
    send(&mut conn, &linux(), valid, later).unwrap();
    let other = claim(&mut conn, &mac(), &pin, Operation::Verify(Os::Macos), later);
    let failure = report(&conn, &other, Os::Macos, false);
    let train = send(&mut conn, &mac(), failure, later).unwrap();
    let repairing = train.status.active.unwrap();
    assert_eq!(repairing.phase, Phase::Repairing);
    assert_eq!(repairing.first_failure_at, Some(later));
    assert_eq!(repairing.defer_at, Some(later.plus_seconds(7200.0)));
    let attribution = claim(
        &mut conn,
        &mac(),
        &pin,
        Operation::Attribute(Os::Macos),
        later,
    );
    assert_ne!(attribution.serial, other.serial);
    let wrong_phase = report(&conn, &attribution, Os::Macos, false);
    assert!(send(&mut conn, &mac(), wrong_phase, later).is_err());
    // The repair worker has recorded a push. A verifier can observe it
    // after restart, but only the worker could have authorized the write.
    let repair = {
        let tx = conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .unwrap();
        let operation = Operation::Repair(pin.head.clone());
        let lease = train::claim(
            &tx,
            &pin,
            &operation,
            &linux(),
            later,
            later.plus_seconds(90.),
        )
        .unwrap();
        let mutation = Mutation {
            lease,
            operation,
            expected_ref: Some(pin.head.clone()),
            target: sha("dddd"),
        };
        assert_eq!(
            train::intent(&tx, &mutation, later).unwrap(),
            train::Intent::New
        );
        tx.commit().unwrap();
        mutation
    };
    let next = send(&mut conn, &linux(), observe(&repair), later)
        .unwrap()
        .status
        .active
        .unwrap();
    assert_eq!(next.pin.generation, 2);
    assert_eq!(next.pin.head, sha("dddd"));
    assert!(train::evidence(&conn, &next.pin).unwrap().is_empty());
    let stale = report(&conn, &current, Os::Linux, true);
    assert!(send(&mut conn, &linux(), stale, later).is_err());
    assert!(status(&conn).unwrap().unwrap().completed.is_empty());
    drop(conn);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn the_first_idle_poll_consumes_only_the_latest_missed_boundary() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    accept(&conn, &sha("cccc"), NOW.plus_seconds(10.0), true).unwrap();
    let pending = poll(Os::Linux, "aaaa", &["bbbb", "cccc"]);
    let later = NOW.plus_seconds(13.0 * 3600.0);
    for at in [NOW.plus_seconds(7.0 * 3600.0), later] {
        let response = send(&mut conn, &linux(), pending.clone(), at).unwrap();
        assert_eq!(response.status.active.unwrap().pin, pin);
        assert!(response.status.pending_boundary.is_some());
    }
    for (writer, os) in [(linux(), Os::Linux), (mac(), Os::Macos)] {
        let lease = claim(&mut conn, &writer, &pin, Operation::Verify(os), later);
        let evidence = report(&conn, &lease, os, true);
        send(&mut conn, &writer, evidence, later).unwrap();
    }
    let promote = intent(
        &mut conn,
        &pin,
        Operation::Promote,
        Some("aaaa"),
        "bbbb",
        later,
    );
    assert!(send(&mut conn, &linux(), observe(&promote), later).is_err());
    let mut verdict: VerifiedPrefix = serde_json::from_value(json!({
        "machine":"m-a", "commit":"bbbb", "state":"verified", "promoted":[{"commit":"bbbb"}]
    }))
    .unwrap();
    assert!(tips::verified_prefix(&mut conn, &verdict, later).is_err());
    verdict.train = Some(promote);
    let mut extra = verdict.clone();
    extra.promoted.as_mut().unwrap().insert(
        0,
        ignite_core::protocol::promotion::PromotedCommit {
            commit: sha("cccc"),
            product: Some(true),
        },
    );
    assert!(tips::verified_prefix_by(&mut conn, Some(&linux()), &extra, later).is_err());
    assert!(tips::verified_prefix_by(&mut conn, Some(&mac()), &verdict, later).is_err());
    tips::verified_prefix_by(&mut conn, Some(&linux()), &verdict, later).unwrap();
    assert!(tips::verified_prefix_by(&mut conn, Some(&linux()), &verdict, later).is_err());
    let merge = intent(
        &mut conn,
        &pin,
        Operation::Reconcile,
        Some("cccc"),
        "dddd",
        later,
    );
    send(&mut conn, &linux(), observe(&merge), later).unwrap();
    assert!(send(&mut conn, &linux(), pending, later).is_err());
    let next = poll(Os::Macos, "bbbb", &["cccc", "dddd"]);
    let result = send(&mut conn, &mac(), next.clone(), later).unwrap();
    let cut = result.status.active.unwrap();
    assert_eq!(cut.cutoff, later);
    assert_eq!(cut.cut, sha("dddd"));
    assert_eq!(cut.pin.train.0, 2);
    assert_eq!(result.groups.len(), 1);
    assert_eq!(result.groups[0].receipt, sha("cccc"));
    assert!(result.status.pending_boundary.is_none());
    assert_eq!(
        send(&mut conn, &mac(), next, later).unwrap().status.active,
        Some(cut)
    );
}

#[test]
fn a_retry_cannot_use_the_previous_attempt_or_replace_the_head() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    let os = Os::Linux;
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(os), NOW);
    let verify = |request| {
        command(Action::Verify {
            lease: lease.clone(),
            request: Box::new(request),
        })
    };
    let begin = verify(Command::Begin {
        commit: pin.head.clone(),
        platform: os,
    });
    let serial = apply_by(&mut conn, &linux(), &begin, NOW)
        .unwrap()
        .serial
        .unwrap();
    let blocked = verify(Command::Attempt {
        serial,
        request: Box::new(Command::Blocked {
            commit: pin.head.clone(),
            platform: os,
            broken_build: false,
            obstacles: vec![],
            omitted: 1,
        }),
    });
    accept(&conn, &sha("cccc"), NOW, true).unwrap();
    apply_by(&mut conn, &linux(), &blocked, NOW).unwrap();
    assert!(apply_by(&mut conn, &linux(), &blocked, NOW).is_err());
    let next = claim(&mut conn, &linux(), &pin, Operation::Verify(os), NOW);
    assert_ne!(next.serial, lease.serial);
    let stale = report(&conn, &lease, os, true);
    assert!(send(&mut conn, &linux(), stale, NOW).is_err());
    let superseded = report(&conn, &next, os, true);
    let newest = claim(&mut conn, &linux(), &pin, Operation::Verify(os), NOW);
    assert_ne!(newest.serial, next.serial);
    assert!(send(&mut conn, &linux(), superseded, NOW).is_err());
    let active = send(
        &mut conn,
        &linux(),
        poll(os, "aaaa", &["bbbb", "cccc"]),
        NOW,
    )
    .unwrap();
    assert_eq!(active.status.active.unwrap().pin, pin);
    assert_eq!(active.groups.len(), 1);
}

#[test]
fn disabling_fences_legacy_commands_and_revokes_live_writers() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let stale = report(&conn, &lease, Os::Linux, true);
    let mut disabled = policy(&conn).unwrap().unwrap();
    disabled.train = None;
    assert!(publish(&conn, &Policy::default()).is_err());
    publish(&conn, &disabled).unwrap();
    assert!(send(&mut conn, &linux(), stale, NOW).is_err());
    assert!(
        send(
            &mut conn,
            &linux(),
            Action::Claim {
                pin,
                operation: Operation::Verify(Os::Linux)
            },
            NOW
        )
        .is_err()
    );
    assert!(matches!(
        train::status(&conn).unwrap().rollback,
        Some(Rollback::Blocked(_))
    ));
    let legacy = Command::Poll {
        master: sha("aaaa"),
        staging: sha("bbbb"),
        history: vec![sha("bbbb")],
        platform: Os::Linux,
        built: None,
        revert: false,
    };
    assert!(apply_by(&mut conn, &linux(), &legacy, NOW).is_err());
}

#[test]
fn a_cut_groups_bundled_tickets_and_keeps_late_receipts_for_another_slot() {
    let mut conn = hub::open_in_memory().unwrap();
    setup(&conn);
    let first = send(&mut conn, &linux(), poll(Os::Linux, "aaaa", &[]), NOW).unwrap();
    assert!(first.status.active.is_none());
    let at = NOW.plus_seconds(7.0 * 3600.0);
    for (ticket, commit) in [("T1", "bbba"), ("T2", "bbbb"), ("T3", "cccc")] {
        conn.execute("INSERT INTO tickets(id,title,status,created_at,created_by,updated_at,version,landed_at,landed,acceptance_id)
            VALUES (?1,'test','closed',?2,'agent',?2,1,?2,?3,?1)",
            params![ticket, NOW.to_string(), json!({"commits":[commit]}).to_string()]).unwrap();
    }
    conn.execute("INSERT INTO edges(src,dst) VALUES ('T3','T1')", [])
        .unwrap();
    accept(&conn, &sha("cccc"), NOW, false).unwrap();
    accept(&conn, &sha("dddd"), at, true).unwrap();
    let result = send(
        &mut conn,
        &linux(),
        poll(Os::Linux, "aaaa", &["bbba", "bbbb", "cccc", "dddd"]),
        at,
    )
    .unwrap();
    assert_eq!(result.status.active.unwrap().cut, sha("cccc"));
    assert_eq!(result.groups[0].commits, [sha("bbba"), sha("bbbb")]);
    assert_eq!(result.groups[0].tickets.len(), 2);
    assert_eq!(result.groups[0].dependents, [sha("cccc")]);
    assert_eq!(status(&conn).unwrap().unwrap().waiting, 1);
}

#[test]
fn a_new_policy_retires_both_the_lease_and_an_incomplete_listing() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    let os = Os::Linux;
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(os), NOW);
    let mut incomplete = report(&conn, &lease, os, true);
    if let Action::Evidence { evidence, .. } = &mut incomplete {
        evidence.listing_complete = false;
    }
    send(&mut conn, &linux(), incomplete, NOW).unwrap();
    let later = NOW.plus_seconds(3.0);
    let renewed = send(&mut conn, &linux(), Action::Renew(lease.clone()), later)
        .unwrap()
        .lease
        .unwrap();
    let expired = report(&conn, &lease, os, true);
    assert!(send(&mut conn, &linux(), expired, later).is_err());
    let batch = Action::Batch {
        lease: renewed.clone(),
        claim: ignite_core::protocol::hub::TipClaim {
            machine: linux(),
            commit: pin.head.clone(),
            family: "unit".into(),
            batch: 0,
            sole: false,
        },
    };
    assert!(
        send(&mut conn, &linux(), batch.clone(), later)
            .unwrap()
            .batch
            .unwrap()
            .granted
    );
    // Listed before the publication, so it carries the old policy's hash, as a verifier's
    // round that the new policy overtakes does.
    let old = report(&conn, &renewed, os, true);
    let mut changed = policy(&conn).unwrap().unwrap();
    changed.builds.insert("compile".into());
    publish(&conn, &changed).unwrap();
    assert!(send(&mut conn, &linux(), batch, later).is_err());
    // The refusal says the generation changed, not that the policy differs, so the daemon
    // follows the new generation instead of filing the refusal as a fault.
    let refusal = send(&mut conn, &linux(), old, later)
        .unwrap_err()
        .to_string();
    assert!(refusal.contains("generation changed"), "{refusal}");
    let current = train::status(&conn).unwrap().active.unwrap().pin;
    assert_eq!(current.head, pin.head);
    assert_eq!(current.generation, pin.generation + 1);
    let next = claim(&mut conn, &linux(), &current, Operation::Verify(os), later);
    let mut wrong = report(&conn, &next, os, true);
    if let Action::Evidence { evidence, .. } = &mut wrong {
        evidence.policy_hash = Policy::default().train_hash();
    }
    assert!(send(&mut conn, &linux(), wrong, later).is_err());
    assert!(train::evidence(&conn, &current).unwrap().is_empty());
}

#[test]
fn a_schedule_change_keeps_the_generation_and_its_evidence() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    let os = Os::Linux;
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(os), NOW);
    let listed = report(&conn, &lease, os, true);
    let mut changed = policy(&conn).unwrap().unwrap();
    let settings = changed.train.as_mut().unwrap();
    settings.interval_hours = 12;
    settings.defer_after_minutes = 30;
    settings.switch_off_unattributed = true;
    settings.repair_after_verdicts = !settings.repair_after_verdicts;
    settings.deadline_minutes += 30;
    settings.helpers.push("helper".into());
    publish(&conn, &changed).unwrap();
    assert_eq!(policy(&conn).unwrap().unwrap(), changed);
    assert_eq!(train::status(&conn).unwrap().active.unwrap().pin, pin);
    send(&mut conn, &linux(), listed, NOW).unwrap();
    assert_eq!(train::evidence(&conn, &pin).unwrap().len(), 1);
    // Any other change still starts a new generation, under the new policy's own hash.
    changed.builds.insert("compile".into());
    publish(&conn, &changed).unwrap();
    let current = train::status(&conn).unwrap().active.unwrap().pin;
    assert_eq!(current.generation, pin.generation + 1);
    let next = claim(&mut conn, &linux(), &current, Operation::Verify(os), NOW);
    let fresh = report(&conn, &next, os, true);
    send(&mut conn, &linux(), fresh, NOW).unwrap();
}

/// A publication that changes only what candidate rounds, nightly sweeps and the weekly deletion
/// batch read keeps the train's generation and the evidence listed under it. Release train 7 lost
/// 88 minutes of verification when a check family joined the nightly rotation.
#[test]
fn a_nightly_only_change_keeps_the_generation_and_its_evidence() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    let os = Os::Linux;
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(os), NOW);
    let listed = report(&conn, &lease, os, true);
    let mut changed = policy(&conn).unwrap().unwrap();
    changed.rotation.insert("iroh".into());
    changed.advisory_families.insert("iroh".into());
    changed.matrix_minutes.insert("full".into(), 120);
    changed.behavior_paths.insert("iroh".into());
    changed.preserve_prefixes.insert("iroh:kept".into());
    publish(&conn, &changed).unwrap();
    assert_eq!(policy(&conn).unwrap().unwrap(), changed);
    assert_eq!(train::status(&conn).unwrap().active.unwrap().pin, pin);
    send(&mut conn, &linux(), listed, NOW).unwrap();
    assert_eq!(train::evidence(&conn, &pin).unwrap().len(), 1);
}

#[test]
fn a_late_witness_invalidates_the_current_generation_only_for_a_member() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let stale = report(&conn, &lease, Os::Linux, true);
    accept(&conn, &sha("cccc"), NOW, true).unwrap();
    let checks = ["unit:displaced".parse().unwrap()];
    super::super::accept_catches(&conn, &sha("cccc"), &checks, Timestamp::EPOCH).unwrap();
    assert_eq!(train::status(&conn).unwrap().active.unwrap().pin, pin);
    super::super::accept_catches(&conn, &pin.head, &checks, Timestamp::EPOCH).unwrap();
    assert!(send(&mut conn, &linux(), stale, NOW).is_err());
    let current = train::status(&conn).unwrap().active.unwrap().pin;
    let lease = claim(
        &mut conn,
        &linux(),
        &current,
        Operation::Verify(Os::Linux),
        NOW,
    );
    let begin = Action::Verify {
        lease,
        request: Box::new(Command::Begin {
            platform: Os::Linux,
            commit: pin.head,
        }),
    };
    let result = apply_by(&mut conn, &linux(), &command(begin), NOW).unwrap();
    assert_eq!(result.displaced_catches, Some(checks.into()));
}

#[test]
fn a_witness_a_verifier_dropped_does_not_hold_promotion() {
    let mut conn = hub::open_in_memory().unwrap();
    setup(&conn);
    let renamed = "unit:renamed".parse().unwrap();
    super::super::accept_catches(&conn, &sha("bbbb"), &[renamed], NOW).unwrap();
    let train = send(&mut conn, &linux(), poll(Os::Linux, "aaaa", &["bbbb"]), NOW).unwrap();
    let pin = train.status.active.unwrap().pin;
    let cut = intent(&mut conn, &pin, Operation::Cut, None, "bbbb", NOW);
    send(&mut conn, &linux(), observe(&cut), NOW).unwrap();
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let linux_pass = report(&conn, &lease, Os::Linux, true);
    send(&mut conn, &linux(), linux_pass, NOW).unwrap();
    let lease = claim(&mut conn, &mac(), &pin, Operation::Verify(Os::Macos), NOW);
    let silent = report(&conn, &lease, Os::Macos, true);
    // The evidence is kept, and the verifiers list the head again instead of promoting.
    let kept = send(&mut conn, &mac(), silent, NOW).unwrap();
    assert_eq!(kept.status.active.unwrap().phase, Phase::Verifying);
    assert_eq!(train::evidence(&conn, &pin).unwrap().len(), 2);
    let lease = claim(&mut conn, &mac(), &pin, Operation::Verify(Os::Macos), NOW);
    let mut dropped = report(&conn, &lease, Os::Macos, true);
    if let Action::Evidence { evidence, .. } = &mut dropped {
        evidence.dropped_witnesses = vec!["unit:renamed".parse().unwrap()];
    }
    send(&mut conn, &mac(), dropped, NOW).unwrap();
    // Linux lists the same family, so it was asked to list the head again too.
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let again = report(&conn, &lease, Os::Linux, true);
    let train = send(&mut conn, &linux(), again, NOW).unwrap();
    assert_eq!(train.status.active.unwrap().phase, Phase::Promoting);
}

#[test]
fn a_build_and_probes_spend_only_the_current_verifiers_slice() {
    let mut conn = hub::open_in_memory().unwrap();
    let mut pin = start(&mut conn);
    let mut changed = policy(&conn).unwrap().unwrap();
    changed.candidate.budget_cpu_minutes = 1;
    changed.candidate.platform_shares = true;
    changed.candidate.revert_first = true;
    publish(&conn, &changed).unwrap();
    pin.generation += 1;
    let begin = |conn: &mut Connection, machine: MachineId, platform| {
        let lease = claim(conn, &machine, &pin, Operation::Verify(platform), NOW);
        let verify = move |req| {
            command(Action::Verify {
                lease: lease.clone(),
                request: Box::new(req),
            })
        };
        let serial = apply_by(
            conn,
            &machine,
            &verify(Command::Begin {
                commit: pin.head.clone(),
                platform,
            }),
            NOW,
        )
        .unwrap()
        .serial
        .unwrap();
        move |conn: &mut Connection, request| {
            apply_by(
                conn,
                &machine,
                &verify(Command::Attempt {
                    serial,
                    request: Box::new(request),
                }),
                NOW,
            )
        }
    };
    let reserve = |platform, name: &str, cost| Command::Reserve {
        platform,
        commit: pin.head.clone(),
        checks: vec![(name.parse().unwrap(), cost)],
    };
    let probe = || Command::Probe {
        platform: Os::Linux,
        checks: vec!["unit:probe".parse().unwrap()],
    };
    let peer = begin(&mut conn, mac(), Os::Macos);
    let first = begin(&mut conn, linux(), Os::Linux);
    assert_eq!(
        peer(&mut conn, reserve(Os::Macos, "unit:peer", 25.))
            .unwrap()
            .admitted,
        1
    );
    conn.execute(
        "INSERT INTO records(machine,verb,class,queued_s,wall_s,cpu_s,peak_mb,ignite,at)
                  VALUES ('m-a','build','tip',0,0,29,0,'x','now')",
        [],
    )
    .unwrap();
    assert_eq!(first(&mut conn, probe()).unwrap().admitted, 1);
    assert!((status(&conn).unwrap().unwrap().reserved_cpu_s - 55.).abs() < 1e-6);
    assert!(first(&mut conn, probe()).unwrap().shortfall.is_some());
    assert!(
        first(&mut conn, reserve(Os::Linux, "unit:local", 1.))
            .unwrap()
            .shortfall
            .is_some()
    );
    // Simulate a dead process. Reclaiming one OS must preserve its peer's reservation.
    let retry = begin(&mut conn, linux(), Os::Linux);
    assert!(first(&mut conn, probe()).is_err());
    assert!((status(&conn).unwrap().unwrap().reserved_cpu_s - 25.).abs() < 1e-6);
    assert_eq!(
        retry(&mut conn, reserve(Os::Linux, "unit:local", 15.))
            .unwrap()
            .admitted,
        1
    );
    assert!(
        peer(&mut conn, reserve(Os::Macos, "unit:extra", 20.))
            .unwrap()
            .shortfall
            .is_some()
    );
}

#[test]
fn an_ordinary_failure_cannot_claim_the_build_exception_or_skip_attribution() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(Os::Linux), NOW);
    let failure = report(&conn, &lease, Os::Linux, false);
    let Action::Evidence { evidence, .. } = failure.clone() else {
        unreachable!()
    };
    let result = evidence.failed[0].clone();
    let premature = Action::BrokenBuild {
        lease,
        evidence,
        build: result.clone(),
        relisted: false,
    };
    assert!(send(&mut conn, &linux(), premature, NOW).is_err());
    assert!(train::evidence(&conn, &pin).unwrap().is_empty());
    send(&mut conn, &linux(), failure, NOW).unwrap();
    let peer = claim(&mut conn, &mac(), &pin, Operation::Verify(Os::Macos), NOW);
    let passed = report(&conn, &peer, Os::Macos, true);
    send(&mut conn, &mac(), passed, NOW).unwrap();
    for at in [NOW, NOW.plus_seconds(7200.)] {
        let operation = Operation::RevertTrain(pin.head.clone());
        let lease = claim(&mut conn, &linux(), &pin, operation.clone(), at);
        let mutation = Mutation {
            lease,
            operation,
            expected_ref: Some(pin.head.clone()),
            target: sha("cccc"),
        };
        assert!(send(&mut conn, &linux(), Action::Intent(mutation.clone()), at).is_err());
        let unowned = Action::Defer {
            mutation,
            sources: vec![pin.head.clone()],
            result: result.clone(),
            owner: "T1".parse().unwrap(),
        };
        assert!(send(&mut conn, &linux(), unowned, at).is_err());
        assert!(train::unfinished(&conn, pin.train).unwrap().is_none());
        assert!(train::dispositions(&conn, pin.train).unwrap().is_empty());
    }
}

#[test]
fn a_verifier_cannot_initiate_a_repair_without_the_owners_checkout() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    for (writer, os) in [(linux(), Os::Linux), (mac(), Os::Macos)] {
        let lease = claim(&mut conn, &writer, &pin, Operation::Verify(os), NOW);
        let failure = report(&conn, &lease, os, false);
        send(&mut conn, &writer, failure, NOW).unwrap();
    }
    assert_eq!(
        train::status(&conn).unwrap().active.unwrap().phase,
        Phase::Repairing
    );
    let action = Action::Claim {
        pin,
        operation: Operation::Repair(sha("bbbb")),
    };
    assert!(send(&mut conn, &linux(), action, NOW).is_err());
}

#[path = "candidate_rollback_tests.rs"]
mod rollback;

#[path = "candidate_relist_tests.rs"]
mod relist;

#[test]
fn a_result_outside_the_listing_cannot_count_toward_completion() {
    let mut conn = hub::open_in_memory().unwrap();
    let pin = start(&mut conn);
    let os = Os::Linux;
    let lease = claim(&mut conn, &linux(), &pin, Operation::Verify(os), NOW);
    // A pass under other inputs would otherwise stand in for the required
    // key, since completion compares the number of results with obligations.
    let mut changed_inputs = report(&conn, &lease, os, true);
    if let Action::Evidence { evidence, .. } = &mut changed_inputs {
        evidence.passed[0].hash = "bd".repeat(32).parse().unwrap();
    }
    assert!(send(&mut conn, &linux(), changed_inputs, NOW).is_err());
    let mut both = report(&conn, &lease, os, true);
    if let Action::Evidence { evidence, .. } = &mut both {
        evidence.failed = evidence.passed.clone();
        evidence.required.push(ResultKey {
            check: "unit:other".parse().unwrap(),
            hash: "ac".repeat(32).parse().unwrap(),
            platform: Some(os),
        });
    }
    assert!(send(&mut conn, &linux(), both, NOW).is_err());
    assert!(train::evidence(&conn, &pin).unwrap().is_empty());
    let exact = report(&conn, &lease, os, true);
    send(&mut conn, &linux(), exact, NOW).unwrap();
    assert_eq!(train::evidence(&conn, &pin).unwrap().len(), 1);
}
