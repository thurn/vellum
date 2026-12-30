//! Real hub authorization and journal transactions, with Git and time in memory.
use super::{SyncVerb, Verb, World, release::release_world};
use ignite_core::config::{Candidate, LandMode, Os};
use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::TicketBrief;
use ignite_core::protocol::tickets::{BatchRequest, Operation as Edit, Status, TicketFields};
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::{
    Command, Policy,
    train::{
        Action, BranchDisposition, LandingGroup, Mutation, Operation, Phase, Pin, Request,
        Settings, VERSION,
    },
};
use ignite_core::traits::{Clock, Git};
use ignite_store::hub::{
    batch, candidate_round, tickets,
    train::{
        self,
        repairs::{self, Cause, Repair, Sighting},
    },
};
use rusqlite::{Connection, Transaction};
use std::sync::atomic::Ordering;

const REF: &str = "refs/builds/current";
const NOW: Timestamp = Timestamp::EPOCH;

fn write(db: &mut Connection, f: impl FnOnce(&Transaction<'_>)) {
    let tx = db.transaction().unwrap();
    f(&tx);
    tx.commit().unwrap();
}

fn advance(tx: &Transaction<'_>, pin: &Pin, op: Operation, head: &Commit) {
    let lease = train::claim(
        tx,
        pin,
        &op,
        &"other".parse().unwrap(),
        NOW,
        NOW.plus_seconds(60.0),
    )
    .unwrap();
    let intent = Mutation {
        lease,
        expected_ref: match op {
            Operation::Cut => None,
            Operation::Promote => Some("aaaa".parse().unwrap()),
            _ => Some(pin.head.clone()),
        },
        operation: op,
        target: head.clone(),
    };
    assert_eq!(train::intent(tx, &intent, NOW).unwrap(), train::Intent::New);
    assert_eq!(
        train::observe(tx, &intent.lease, &intent.id(), Some(head), NOW).unwrap(),
        train::Completion::Finalized
    );
}

fn database() -> (Connection, TicketId) {
    let mut db = ignite_store::hub::open_in_memory().unwrap();
    db.execute(
        "INSERT INTO machines(id,name,os,cores,memory_mb,version,last_seen) VALUES
        ('other','other','linux',8,8192,'test',?1)",
        [NOW.to_string()],
    )
    .unwrap();
    db.execute(
        "UPDATE machines SET train_version=?1",
        [ignite_core::tipround::shared::train::VERSION],
    )
    .unwrap();
    candidate_round::publish(
        &db,
        &Policy {
            candidate: Candidate {
                enabled: true,
                canonical_hosts: [(Os::Linux, "other".into())].into(),
                ..Default::default()
            },
            train_version: Some(VERSION),
            train: Some(Settings {
                reference: REF.into(),
                interval_hours: 6,
                defer_after_minutes: 120,
                switch_off_unattributed: false,
                repair_after_verdicts: false,
                repair_silent_minutes: 0,
                deadline_minutes: 0,
                helpers: Vec::new(),
            }),
            ..Policy::default()
        },
    )
    .unwrap();
    let batch::BatchOutcome::Applied(created) = batch::apply(
        &mut db,
        &BatchRequest {
            preconditions: vec![],
            ops: vec![Edit::Create {
                fields: TicketFields {
                    title: Some("Fix the release".into()),
                    ..Default::default()
                },
                parent: None,
                deps: vec![],
                request_key: None,
            }],
        },
        "test",
        "m-1",
        NOW,
    )
    .unwrap() else {
        panic!()
    };
    let id = created.results[0].id.clone();
    (db, id)
}

pub(super) fn repair() -> (World, TicketId, Pin) {
    let mut w = release_world(
        vec![("rel:build", vec!["ignite/lib.rs", "b.txt"])],
        vec![],
        vec![],
    );
    w.ctx.config.train.enabled = true;
    w.ctx.config.repository.train = Some(REF.into());
    w.ctx.config.land.mode = LandMode::Verdict;
    let (mut db, id) = database();
    let cut = w.git.tip_now();
    w.git
        .repo
        .lock()
        .unwrap()
        .other_tips
        .insert(REF.into(), cut.clone());
    write(&mut db, |tx| {
        let pin = train::start(
            tx,
            &"aaaa".parse().unwrap(),
            NOW,
            &cut,
            &[LandingGroup {
                receipt: cut.clone(),
                accepted_at: NOW,
                commits: vec![cut.clone()],
                tickets: vec![],
                dependents: vec![],
            }],
            NOW,
        )
        .unwrap()
        .pin;
        advance(tx, &pin, Operation::Cut, &cut);
        let lease = train::claim(
            tx,
            &pin,
            &Operation::Verify(Os::Linux),
            &"other".parse().unwrap(),
            NOW,
            NOW.plus_seconds(60.0),
        )
        .unwrap();
        train::note_failure(tx, &lease, 120, NOW).unwrap();
        train::set_phase(tx, &lease, Phase::Repairing, NOW).unwrap();
        repairs::save(
            tx,
            pin.train,
            &id,
            &Repair {
                cause: Cause::Unattributed,
                landing: None,
                original_authors: std::collections::BTreeMap::new(),
                evidence: vec![Sighting {
                    pin,
                    platform: Os::Linux,
                    result: None,
                    attribution: None,
                    infrastructure: None,
                    no_verdict: false,
                    listing_output: None,
                }],
                staging_since: None,
            },
        )
        .unwrap();
    });
    let target = claim(&mut db, &id);
    let pin = target.pin.clone();
    w.trees.continuation.lock().unwrap().repair = Some(target);
    *w.hub.regression_db.lock().unwrap() = Some(db);
    w.hold(
        "tree-01",
        id.as_str(),
        "local_a",
        &[("ignite/lib.rs", "fixed")],
    );
    w.git.land_other(&[("a.txt", "later staging work")]);
    (w, id, pin)
}

pub(super) fn compete(w: &World, pin: &Pin) -> Commit {
    let next = {
        let mut repo = w.git.repo.lock().unwrap();
        let next = repo.commit(
            Some(&pin.head),
            &super::repo::edits(&[("b.txt", "other repair")]),
        );
        repo.other_tips.insert(REF.into(), next.clone());
        next
    };
    write(
        w.hub.regression_db.lock().unwrap().as_mut().unwrap(),
        |tx| {
            advance(tx, pin, Operation::Repair(pin.head.clone()), &next);
        },
    );
    next
}

#[test]
fn train_repair_queues_the_confirmed_commit_without_self_deploying_or_receipting_staging() {
    let (w, id, pin) = repair();
    let staging = w.git.tip_now();
    w.git.push_lands_then_fails.store(true, Ordering::SeqCst);
    let reply = w.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let head = w.git.tip(REF).unwrap();
    assert_eq!(w.git.parent_of(&head), Some(pin.head));
    assert_eq!(w.git.tip_now(), staging);
    assert!(w.git.pushes().is_empty());
    assert_eq!(super::release::released(&w), [REF]);
    assert!(w.landings().is_empty());
    assert!(w.hub.hub.queued_releases().is_empty());
    assert!(w.trees.tickets.lock().unwrap().is_empty());
    let db = w.hub.regression_db.lock().unwrap();
    let db = db.as_ref().unwrap();
    let current = train::status(db).unwrap().active.unwrap();
    assert_eq!(current.pin.head, head);
    assert_eq!(current.pin.generation, 2);
    let queue = train::dispositions(db, pin.train).unwrap();
    assert_eq!(queue.len(), 1);
    assert_eq!(queue[0].source, head);
    assert_eq!(queue[0].owner, id);
    assert_eq!(queue[0].staging, BranchDisposition::Pending);
    assert_eq!(
        tickets::load(db, id.as_str()).unwrap().unwrap().status,
        Status::Closed
    );
    assert_eq!(
        db.query_row("SELECT count(*) FROM candidate_receipts", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
}

#[test]
fn sync_follows_the_same_train_after_a_competing_append() {
    let (w, _, pin) = repair();
    let next = compete(&w, &pin);
    let req = w.request("sync", "tree-01", "local_a", &[]);
    let mut ctx = w.ctx.clone();
    ctx.session.clone_from(&req.session);
    ctx.tree = Some("tree-01".parse().unwrap());
    let reply = SyncVerb {
        landing: w.landing.clone(),
    }
    .run(&ctx, &req);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains(REF), "{}", reply.text);
    assert_eq!(w.git.repo.lock().unwrap().base[&req.cwd], next);
}

#[test]
fn a_competing_train_append_rebases_and_gates_again() {
    let (w, _, pin) = repair();
    let w = std::sync::Arc::new(w);
    let other = w.clone();
    w.queue_hook(move || {
        compete(&other, &pin);
    });
    let reply = w.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(w.gate.judged.lock().unwrap().len(), 2);
    let head = w.git.tip(REF).unwrap();
    assert_eq!(
        w.git
            .changed(&w.git.parent_of(&head).unwrap(), &head)
            .unwrap(),
        ["ignite/lib.rs"]
    );
    assert_eq!(super::release::released(&w), [REF]);
}

#[test]
fn a_repair_finishing_after_promotion_cannot_push() {
    let (w, _, pin) = repair();
    let hub = w.hub.clone();
    w.queue_hook(move || {
        write(hub.regression_db.lock().unwrap().as_mut().unwrap(), |tx| {
            let worker = "other".parse().unwrap();
            for phase in [Phase::Verifying, Phase::Promoting] {
                let lease = train::claim(
                    tx,
                    &pin,
                    &Operation::Verify(Os::Linux),
                    &worker,
                    NOW,
                    NOW.plus_seconds(60.0),
                )
                .unwrap();
                train::set_phase(tx, &lease, phase, NOW).unwrap();
            }
            advance(tx, &pin, Operation::Promote, &pin.head);
        });
    });
    let reply = w.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert!(super::release::released(&w).is_empty() && w.git.pushes().is_empty());
}

#[test]
fn an_expired_writer_cannot_finalize_or_repeat_a_train_push() {
    let (w, _, pin) = repair();
    let checks = ["rel:deferred"
        .parse::<ignite_core::ids::CheckName>()
        .unwrap()];
    w.gate.displaced.lock().unwrap().extend(checks.clone());
    let clock = w.clock.clone();
    *w.git.on_branch_push.lock().unwrap() = Some(Box::new(move || clock.advance(3600.0)));
    let reply = w.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert_ne!(w.land_as("tree-01", "local_a").exit, Exit::Success);
    assert_eq!(super::release::released(&w), [REF]);
    let mut db = w.hub.regression_db.lock().unwrap();
    let db = db.as_mut().unwrap();
    assert_eq!(train::status(db).unwrap().active.unwrap().pin, pin);
    assert!(train::dispositions(db, pin.train).unwrap().is_empty());
    let effect = train::unfinished(db, pin.train).unwrap().unwrap();
    assert!(effect.intent.lease.expires_at <= w.clock.now());

    // A canonical host may recover the accepted push using only a ref read.
    let machine = ignite_core::protocol::hub::MachineRegister {
        machine: "other".parse().unwrap(),
        name: "other".into(),
        os: Os::Linux,
        cores: 8,
        memory_mb: 16_000,
        families: vec![],
        version: "test".into(),
    };
    ignite_store::hub::fleet::register(db, &machine, w.clock.now()).unwrap();
    db.execute(
        "UPDATE machines SET train_version=?1",
        [ignite_core::tipround::shared::train::VERSION],
    )
    .unwrap();

    let mut send = |action| {
        let cmd = Command::Train(Box::new(Request {
            version: VERSION,
            action,
        }));
        candidate_round::apply_by(db, &machine.machine, &cmd, w.clock.now())
    };
    let grant = send(Action::Claim {
        pin: pin.clone(),
        operation: effect.intent.operation.clone(),
    })
    .unwrap()
    .train
    .unwrap();
    assert!(!grant.push_authorized);
    let mut retry = effect.intent.clone();
    retry.lease = grant.lease.clone().unwrap();
    assert!(send(Action::Intent(retry)).is_err());
    let observed = Action::Observed {
        lease: grant.lease.unwrap(),
        effect: effect.intent.id(),
        remote: Some(w.git.tip(REF).unwrap()),
    };
    send(observed.clone()).unwrap();
    assert!(send(observed).is_err());
    let next = Pin {
        head: effect.intent.target.clone(),
        generation: pin.generation + 1,
        ..pin.clone()
    };
    let grant = send(Action::Claim {
        pin: next.clone(),
        operation: Operation::Verify(Os::Linux),
    })
    .unwrap()
    .train
    .unwrap();
    let begin = send(Action::Verify {
        lease: grant.lease.unwrap(),
        request: Box::new(Command::Begin {
            platform: Os::Linux,
            commit: next.head,
        }),
    })
    .unwrap();
    assert_eq!(begin.displaced_catches, Some(checks.into()));
    assert_eq!(train::dispositions(db, pin.train).unwrap().len(), 1);
    assert_eq!(
        train::status(db).unwrap().active.unwrap().pin.head,
        effect.intent.target
    );
    assert_eq!(super::release::released(&w), [REF]);
}

#[test]
fn a_failed_repair_gate_leaves_both_refs_alone() {
    let (w, _, _) = repair();
    w.gate.failing.lock().unwrap().insert("rel:build".into());
    let reply = w.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(super::release::released(&w).is_empty() && w.git.pushes().is_empty());
}

fn claim(db: &mut Connection, id: &TicketId) -> ignite_core::protocol::hub::TrainRepairTarget {
    let claim = ignite_hub::routes::Request {
        method: "POST".into(),
        path: "/claims".into(),
        query: vec![],
        headers: vec![],
        writer: Some(ignite_hub::auth::Writer {
            machine: "m-1".parse().unwrap(),
            actor: "test".into(),
        }),
        body: serde_json::to_vec(
            &serde_json::json!({"ticket":id,"machine":"m-1","session":"local_a","tree":"tree-01"}),
        )
        .unwrap(),
    };
    let reply = ignite_hub::routes::dispatch::handle(db, &claim, NOW, &[]).unwrap();
    assert_eq!(
        reply.status,
        200,
        "{}",
        String::from_utf8_lossy(&reply.body)
    );
    serde_json::from_slice::<TicketBrief>(&reply.body)
        .unwrap()
        .repair_target
        .unwrap()
}
