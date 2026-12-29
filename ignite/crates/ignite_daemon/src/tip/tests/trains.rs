//! Two canonical verifiers share the real train journal and a scripted remote.

use super::*;
use crate::server::Verb;
use crate::testhub::SpyHub;
use ignite_core::protocol::client::Exit;
use ignite_core::tipround::shared::Policy;
use ignite_core::tipround::shared::train::{Action, Mutation, Operation, Phase, Pin, Record};
use ignite_store::hub::{candidate_round, train as journal};
use std::sync::Mutex;

const REF: &str = "refs/builds/review";
pub(super) const CUT: &str = "bbbb001";
const NOW: Timestamp = Timestamp::EPOCH;

pub(super) struct Fleet {
    pub(super) world: World,
    pub(super) linux: Context,
    windows: Context,
    pub(super) db: Arc<Mutex<rusqlite::Connection>>,
}

impl Fleet {
    pub(super) fn new() -> Self {
        let world = World::new();
        world.work.add_landing("TK.1", &[CUT], &["src/a"]);
        world.land(&commit(CUT));
        let (mut linux, _, db) = shared::shared(&world);
        linux.config.train.enabled = true;
        linux.config.repository.train = Some(REF.into());
        linux
            .config
            .candidate
            .canonical_hosts
            .insert(Os::Windows, "windows".into());
        {
            let conn = db.lock().unwrap();
            conn.execute(
                "INSERT INTO machines(id,name,os,cores,memory_mb,version,last_seen) VALUES
                ('m-1','local','linux',8,8192,'test',?1),('m-2','windows','windows',8,8192,'test',?1)",
                [NOW.to_string()],
            ).unwrap();
            conn.execute(
                "UPDATE machines SET train_version=?1",
                [ignite_core::tipround::shared::train::VERSION],
            )
            .unwrap();
            candidate_round::publish(&conn, &Policy::from_config(&linux.config)).unwrap();
        }
        let mut windows = linux.clone();
        windows.machine = MachineId::new("m-2").unwrap();
        for ctx in [&mut linux, &mut windows] {
            ctx.hub = Arc::new(
                SpyHub::new(world.hub.clone())
                    .with_candidates(db.clone())
                    .with_clock(world.clock.clone())
                    .with_verifier(ctx.machine.clone()),
            );
        }
        Self {
            world,
            linux,
            windows,
            db,
        }
    }

    pub(super) fn local(&self) -> TipVerifier {
        self.world.verifier().with_host("local")
    }

    fn peer(&self) -> TipVerifier {
        self.world.verifier().with_host("windows")
    }

    fn land(&self, sha: &str, repair: bool) {
        let tip = commit(sha);
        self.world.work.add_landing("TK.2", &[sha], &["src/b"]);
        self.world.land(&tip);
        candidate_round::accept(&self.db.lock().unwrap(), &tip, NOW, repair).unwrap();
    }

    pub(super) fn active(&self) -> Record {
        journal::status(&self.db.lock().unwrap())
            .unwrap()
            .active
            .unwrap()
    }

    fn intent(&self, pin: &Pin, operation: Operation, target: &Commit) -> Mutation {
        let (_, reply) = train::send(
            &self.linux,
            Action::Claim {
                pin: pin.clone(),
                operation: operation.clone(),
            },
        )
        .unwrap();
        let mutation = Mutation {
            lease: reply.lease.unwrap(),
            operation,
            expected_ref: self.world.git.tip(REF).ok(),
            target: target.clone(),
        };
        assert!(
            train::send(&self.linux, Action::Intent(mutation.clone()))
                .unwrap()
                .1
                .push_authorized
        );
        mutation
    }

    fn interrupted_cut(&self) -> Mutation {
        let cut = commit(CUT);
        train::send(
            &self.linux,
            Action::Poll {
                platform: Os::Linux,
                master: self.world.master(),
                staging: cut.clone(),
                history: vec![cut.clone()],
                remote: None,
            },
        )
        .unwrap();
        self.intent(&self.active().pin, Operation::Cut, &cut)
    }

    fn repair(&self) -> Commit {
        let pin = self.active().pin;
        self.phase(&pin, Phase::Repairing);
        replace_pin(&self.db, &self.world.git, &self.linux, NOW)
    }

    fn phase(&self, pin: &Pin, phase: Phase) {
        let mut db = self.db.lock().unwrap();
        let tx = db.transaction().unwrap();
        let lease = journal::claim(
            &tx,
            pin,
            &Operation::Verify(Os::Linux),
            &self.linux.machine,
            NOW,
            NOW.plus_seconds(90.),
        )
        .unwrap();
        journal::set_phase(&tx, &lease, phase, NOW).unwrap();
        tx.commit().unwrap();
    }
}

/// A repair worker records its intent and moves the train ref, so the hub replaces the pin of the
/// repairing generation with a new head.
fn replace_pin(
    db: &Mutex<rusqlite::Connection>,
    git: &FakeGit,
    linux: &Context,
    now: Timestamp,
) -> Commit {
    let pin = journal::status(&db.lock().unwrap())
        .unwrap()
        .active
        .unwrap()
        .pin;
    let head = commit("ffee003");
    // Simulate the repair worker's recorded intent before the verifier
    // sees the new head on the remote.
    let change = {
        let mut db = db.lock().unwrap();
        let tx = db.transaction().unwrap();
        let operation = Operation::Repair(pin.head.clone());
        let lease = journal::claim(
            &tx,
            &pin,
            &operation,
            &linux.machine,
            now,
            now.plus_seconds(90.),
        )
        .unwrap();
        let mutation = Mutation {
            lease,
            operation,
            expected_ref: Some(pin.head),
            target: head.clone(),
        };
        assert_eq!(
            journal::intent(&tx, &mutation, now).unwrap(),
            journal::Intent::New
        );
        tx.commit().unwrap();
        mutation
    };
    git.set_tip(REF, head.clone());
    train::send(
        linux,
        Action::Observed {
            effect: change.id(),
            lease: change.lease,
            remote: Some(head.clone()),
        },
    )
    .unwrap();
    head
}

#[test]
fn canonical_hosts_and_a_restarted_verb_build_the_cut_after_an_urgent_staging_repair() {
    let fleet = Fleet::new();
    let cut = commit(CUT);
    let selected = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    let request = TipRoundVerb::selected_request(&selected, Seq(0), &fleet.linux.repo);
    fleet.land("cccc002", false);
    assert_eq!(
        fleet.peer().next_target(&fleet.windows).unwrap(),
        Some(cut.clone())
    );
    fleet.land("dddd003", true);
    assert_eq!(
        fleet.local().next_target(&fleet.linux).unwrap(),
        Some(cut.clone())
    );
    let mut win = check("other", 'b');
    win.key.platform = Some(Os::Windows);
    fleet
        .world
        .work
        .set_checks(&cut, vec![check("portable", 'a'), win]);
    let verb = TipRoundVerb::new(fleet.world.work.clone(), "test", "local", None);
    let reply = verb.run(&fleet.linux, &request);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    fleet.peer().round(&fleet.windows, 0).unwrap().unwrap();
    let runs = fleet.world.work.runs();
    assert_eq!(runs.len(), 2, "{runs:?}");
    assert_eq!(runs[0].0, fleet.linux.machine);
    assert_eq!(runs[1].0, fleet.windows.machine);
    assert!(runs.iter().all(|run| run.1 == cut));
    assert_eq!(fleet.active().phase, Phase::Promoting);
    assert_eq!(fleet.world.master(), commit("aaaa000"));
    assert_eq!(fleet.world.git.pushes().len(), 1);
    let id = fleet.active().pin.train;
    let groups = journal::groups(&fleet.db.lock().unwrap(), id).unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].commits, [cut]);
}

/// A host whose platform has no checks in the train (its native families are all deferred,
/// and the portable families went to another host) is left out of the published roster. The
/// train promotes on the other host's evidence alone and never selects the left-out host,
/// so a host that is off for the evening cannot hold the train. Both the hub and the verifier
/// accept that evidence as sealing the train, so it reaches `master`.
#[test]
fn a_host_left_out_of_the_train_roster_neither_verifies_nor_holds_the_train() {
    let fleet = Fleet::new();
    {
        let mut policy = Policy::from_config(&fleet.linux.config);
        policy.train_platforms = [Os::Linux].into();
        candidate_round::publish(&fleet.db.lock().unwrap(), &policy).unwrap();
    }
    let cut = commit(CUT);
    let selected = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    let request = TipRoundVerb::selected_request(&selected, Seq(0), &fleet.linux.repo);
    fleet
        .world
        .work
        .set_checks(&cut, vec![check("portable", 'a')]);
    let verb = TipRoundVerb::new(fleet.world.work.clone(), "test", "local", None);
    let reply = verb.run(&fleet.linux, &request);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(fleet.active().phase, Phase::Promoting);
    let runs = fleet.world.work.runs();
    assert!(
        runs.iter().all(|run| run.0 == fleet.linux.machine),
        "{runs:?}"
    );
    assert_eq!(fleet.recover(), TipOutcome::Verified);
    assert_eq!(fleet.world.master(), cut);
}

#[test]
fn fleet_reports_a_failed_claim_and_the_next_successful_verification() {
    let fleet = Fleet::new();
    let mut verifier = fleet.local();
    let selected = verifier.next_candidate(&fleet.linux).unwrap().unwrap();
    let latest = || {
        journal::report(&fleet.db.lock().unwrap(), None, NOW)
            .unwrap()
            .unwrap()
            .progress
            .remove(0)
            .last_round
            .unwrap()
    };
    fleet.world.git.set_tip(REF, commit("cccc002"));
    let failure = verifier
        .verify_selected(&fleet.linux, &selected)
        .unwrap_err();
    let failed = latest();
    assert_eq!(failed.error, Some(failure.to_string()));
    assert_eq!(failed.ran, 0);
    assert!(train::send(&fleet.windows, Action::Round(failed)).is_err());

    fleet.world.git.set_tip(REF, selected.commit.clone());
    fleet
        .world
        .work
        .set_checks(&selected.commit, vec![check("portable", 'a')]);
    verifier.verify_selected(&fleet.linux, &selected).unwrap();
    let passed = latest();
    assert_eq!(passed.error, None);
    assert_eq!(passed.platform, Os::Linux);
    assert_eq!((passed.ran, passed.cached, passed.verdicts), (1, 0, 1));
}

#[test]
fn a_lost_push_reply_is_recovered_by_observation_without_another_push() {
    let fleet = Fleet::new();
    let intent = fleet.interrupted_cut();
    let cut = commit(CUT);
    fleet
        .world
        .git
        .replace_observed(&fleet.linux.repo, &cut, REF, None)
        .unwrap();
    fleet.land("cccc002", true);
    assert_eq!(
        fleet.local().next_target(&fleet.linux).unwrap(),
        Some(cut.clone())
    );
    let saved = journal::effect(&fleet.db.lock().unwrap(), &intent.id())
        .unwrap()
        .unwrap();
    assert_eq!(saved.intent, intent);
    assert!(saved.finalized_at.is_some());
    assert_eq!(fleet.peer().next_target(&fleet.windows).unwrap(), Some(cut));
    assert_eq!(fleet.world.git.pushes().len(), 1);
}

#[test]
fn a_mismatch_after_intent_never_authorizes_a_second_write() {
    let fleet = Fleet::new();
    let intent = fleet.interrupted_cut();
    let other = commit("cccc002");
    fleet.world.git.set_tip(REF, other.clone());
    for _ in 0..2 {
        assert!(fleet.local().next_target(&fleet.linux).is_err());
    }
    let saved = journal::effect(&fleet.db.lock().unwrap(), &intent.id())
        .unwrap()
        .unwrap();
    assert_eq!(saved.observed.unwrap().remote, Some(other));
    assert!(saved.finalized_at.is_none());
    assert!(fleet.world.git.pushes().is_empty());
    assert_eq!(fleet.active().phase, Phase::Preparing);
}

#[test]
fn a_new_train_generation_outside_staging_is_the_only_tree_a_new_verb_can_build() {
    let fleet = Fleet::new();
    let original = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    let verb = TipRoundVerb::new(fleet.world.work.clone(), "test", "local", None);
    let stale = TipRoundVerb::selected_request(&original, Seq(0), &fleet.linux.repo);
    fleet.land("cccc002", false);
    let head = fleet.repair();
    fleet.world.git.set_not_ancestor(&head, &commit("cccc002"));
    assert_ne!(verb.run(&fleet.linux, &stale).exit, Exit::Success);
    assert!(fleet.world.work.runs().is_empty());
    let selected = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    assert_eq!(selected.pin.as_ref().unwrap().generation, 2);
    assert_eq!(selected.commit, head);
    fleet
        .world
        .work
        .set_checks(&head, vec![check("fixed", 'f')]);
    let request = TipRoundVerb::selected_request(&selected, Seq(0), &fleet.linux.repo);
    let reply = verb.run(&fleet.linux, &request);
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(fleet.world.work.runs()[0].1, head);
    assert_eq!(
        fleet.peer().next_target(&fleet.windows).unwrap(),
        Some(head)
    );
}

#[test]
fn only_the_shipped_head_may_be_absent_from_staging() {
    let fleet = Fleet::new();
    let base = fleet.world.master();
    fleet.world.git.set_not_ancestor(&base, &commit(CUT));
    assert!(fleet.local().next_target(&fleet.linux).is_err());
    assert!(
        journal::status(&fleet.db.lock().unwrap())
            .unwrap()
            .active
            .is_none()
    );
    assert!(fleet.world.git.pushes().is_empty());

    let fleet = Fleet::new();
    fleet.local().next_target(&fleet.linux).unwrap().unwrap();
    let head = fleet.repair();
    fleet.land("cccc002", false);
    fleet.world.git.set_tip("master", head.clone());
    fleet.world.git.set_not_ancestor(&head, &commit("cccc002"));
    assert!(fleet.local().next_target(&fleet.linux).is_err());
    let pin = fleet.active().pin;
    fleet.phase(&pin, Phase::Promoting);
    assert!(fleet.local().next_target(&fleet.linux).is_err());
    let mut db = fleet.db.lock().unwrap();
    let tx = db.transaction().unwrap();
    let lease = journal::claim(
        &tx,
        &pin,
        &Operation::Promote,
        &fleet.linux.machine,
        NOW,
        NOW.plus_seconds(90.),
    )
    .unwrap();
    let mutation = Mutation {
        lease,
        operation: Operation::Promote,
        expected_ref: Some(base),
        target: head.clone(),
    };
    assert_eq!(
        journal::intent(&tx, &mutation, NOW).unwrap(),
        journal::Intent::New
    );
    tx.commit().unwrap();
    drop(db);
    let recovery = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    assert_eq!(recovery.recovery, Some(Operation::Promote));
    // A journal intent alone cannot replace the missing canonical passes.
    assert!(
        fleet
            .local()
            .verify_selected(&fleet.linux, &recovery)
            .is_err()
    );
    let mut db = fleet.db.lock().unwrap();
    let tx = db.transaction().unwrap();
    assert_eq!(
        journal::observe(&tx, &mutation.lease, &mutation.id(), Some(&head), NOW).unwrap(),
        journal::Completion::Finalized
    );
    tx.commit().unwrap();
    drop(db);
    assert_eq!(
        fleet
            .peer()
            .next_candidate(&fleet.windows)
            .unwrap()
            .unwrap()
            .recovery,
        Some(Operation::Reconcile)
    );
    assert_eq!(fleet.active().phase, Phase::Reconciling);
    assert_eq!(fleet.active().pin, pin);
    fleet
        .world
        .git
        .set_not_ancestor(&commit(CUT), &commit("cccc002"));
    assert!(fleet.local().next_target(&fleet.linux).is_err());
}

#[test]
fn an_unreported_ancestor_cannot_ride_a_later_receipt_into_the_cut() {
    let fleet = Fleet::new();
    fleet
        .world
        .work
        .add_landing("TK.9", &["eeee009"], &["src/z"]);
    fleet.land("ffff010", false);
    assert!(fleet.local().next_target(&fleet.linux).is_err());
    assert!(fleet.world.git.pushes().is_empty());
}

#[test]
fn a_policy_change_rejects_a_delayed_round_even_when_the_sha_is_unchanged() {
    let mut fleet = Fleet::new();
    let selected = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    let request = TipRoundVerb::selected_request(&selected, Seq(0), &fleet.linux.repo);
    let verb = TipRoundVerb::new(fleet.world.work.clone(), "test", "local", None);
    fleet.linux.config.candidate.budget_cpu_minutes += 1;
    candidate_round::publish(
        &fleet.db.lock().unwrap(),
        &Policy::from_config(&fleet.linux.config),
    )
    .unwrap();
    let fresh = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    assert_eq!(fresh.commit, selected.commit);
    assert_ne!(fresh.pin, selected.pin);
    assert_ne!(verb.run(&fleet.linux, &request).exit, Exit::Success);
    assert!(fleet.world.work.runs().is_empty());
    assert_eq!(fleet.world.git.pushes().len(), 1);
}

#[test]
fn an_unexpected_ref_change_before_checkout_never_becomes_a_new_candidate() {
    let fleet = Fleet::new();
    let old = commit("eeee002");
    fleet.world.git.set_tip(REF, old.clone());
    let selected = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    let request = TipRoundVerb::selected_request(&selected, Seq(0), &fleet.linux.repo);
    let verb = TipRoundVerb::new(fleet.world.work.clone(), "test", "local", None);
    assert_eq!(fleet.world.git.tip(REF).unwrap(), commit(CUT));
    fleet.world.git.set_tip(REF, old.clone());
    assert_ne!(verb.run(&fleet.linux, &request).exit, Exit::Success);
    assert!(fleet.peer().next_target(&fleet.windows).is_err());
    assert_eq!(fleet.world.git.tip(REF).unwrap(), old);
    assert!(fleet.world.work.runs().is_empty());
    assert_eq!(fleet.world.git.pushes().len(), 1);
}

#[test]
fn a_running_daemon_refreshes_the_train_ref_and_fences_the_previous_policy() {
    let world = World::new();
    let mut ctx = world.ctx("m-1");
    let config = CONFIG.replace("[repository]", &format!("[repository]\ntrain = '{REF}'"));
    for (sha, enabled) in [("bbbb001", true), ("cccc002", false)] {
        let tip = commit(sha);
        world.land(&tip);
        world.git.set_file(
            &tip,
            "ignite.toml",
            &format!("{config}\n[candidate]\nenabled=true\ncanonical_hosts.linux='local'\n[train]\nenabled={enabled}"),
        );
        assert!(crate::manifests::candidate_policy_changed(&ctx));
        crate::manifests::refresh_tip_policy(&mut ctx);
        assert_eq!(ctx.config.effective_train().is_some(), enabled);
        assert_eq!(ctx.config.repository.train.as_deref(), Some(REF));
        assert!(!crate::manifests::candidate_policy_changed(&ctx));
    }
}

#[path = "train_slices.rs"]
mod slices;

#[path = "train_gives_way.rs"]
mod gives_way;
#[path = "train_relanded.rs"]
mod relanded;
#[path = "train_search.rs"]
mod search;
#[path = "train_undo.rs"]
mod undo;

#[path = "train_nomination.rs"]
mod nomination;
#[path = "train_recheck.rs"]
mod recheck;

#[path = "train_held.rs"]
mod held;
#[path = "train_replaced.rs"]
mod replaced;

#[path = "train_propagation.rs"]
mod propagation;

#[path = "train_copy_turn.rs"]
mod copy_turn;

#[path = "train_delivery.rs"]
mod delivery;

#[path = "train_owed.rs"]
mod owed;

#[path = "train_journey.rs"]
mod journey;

#[path = "train_selection.rs"]
pub(super) mod selection;

#[path = "train_interim.rs"]
mod interim;

#[path = "train_settled.rs"]
mod settled;

#[path = "train_deferred.rs"]
mod deferred;
#[path = "train_deferred_replay.rs"]
mod deferred_replay;
#[path = "train_whole.rs"]
mod whole;

#[path = "train_early.rs"]
mod early;
#[path = "train_helpers.rs"]
mod helpers;

#[test]
fn a_check_listed_twice_with_the_same_key_is_one_train_obligation() {
    let first = check("twice", 'a');
    let other = check("other", 'b');
    let rehashed = check("twice", 'c');
    let kept = crate::tip::train::distinct_keys(vec![
        first.clone(),
        other.clone(),
        first.clone(),
        rehashed.clone(),
    ]);
    let keys: Vec<_> = kept.iter().map(|c| c.key.clone()).collect();
    assert_eq!(keys, [first.key, other.key, rehashed.key]);
}

#[path = "train_disruptions.rs"]
mod disruptions;

#[path = "train_recut.rs"]
mod recut;

#[test]
fn only_a_running_round_with_an_unexpired_verify_lease_holds_the_restart() {
    use crate::steps::{Kind, Steps, Work};
    use ignite_core::protocol::client::Reply;
    let fleet = Fleet::new();
    let mut verifier = fleet
        .local()
        .with_memory(ignite_store::local::open_in_memory().unwrap());
    let selected = verifier.next_candidate(&fleet.linux).unwrap().unwrap();
    let db = verifier.saved.as_ref().unwrap().conn.clone();
    let handles = crate::handles::Handles::open(fleet.world.clock.clone(), db.clone()).unwrap();
    let handle = handles.create(ROUND_VERB, None, None);
    let steps = Steps::new(fleet.world.clock.clone());
    let activity = steps.begin(Kind::Verb(ROUND_VERB.into()), Work::default());
    activity.attach_handle(&handle);
    let _entered = activity.enter();
    let live = |now| train::verifying(&db.lock().unwrap(), now);
    assert_eq!(live(NOW), None);
    verifier.claim_train(&fleet.linux, &selected).unwrap();
    assert_eq!(live(NOW), Some(handle.clone()));
    assert_eq!(live(NOW.plus_seconds(86400.0)), None);
    handles.finish(&handle, Reply::text(Exit::Success, "done"));
    let _next = handles.create(ROUND_VERB, None, None);
    assert_eq!(live(NOW), None);
}

/// Verifies the cut on Linux with a hub that answers the evidence post with `refusal`, and
/// returns the justiciar reports the round filed.
fn refused_evidence_reports(
    refusal: &'static str,
) -> Vec<ignite_core::protocol::hub::JusticiarReport> {
    let mut fleet = Fleet::new();
    let cut = commit(CUT);
    fleet.linux.hub = Arc::new(
        SpyHub::new(fleet.world.hub.clone())
            .with_candidates(fleet.db.clone())
            .with_clock(fleet.world.clock.clone())
            .with_verifier(fleet.linux.machine.clone())
            .refusing(move |name| {
                (name == "train_evidence")
                    .then(|| ignite_core::traits::Error::Conflict(refusal.to_owned()))
            }),
    );
    let selected = fleet.local().next_candidate(&fleet.linux).unwrap().unwrap();
    let request = TipRoundVerb::selected_request(&selected, Seq(0), &fleet.linux.repo);
    fleet
        .world
        .work
        .set_checks(&cut, vec![check("portable", 'a')]);
    let verb = TipRoundVerb::new(fleet.world.work.clone(), "test", "local", None);
    let reply = verb.run(&fleet.linux, &request);
    assert_ne!(reply.exit, Exit::Success, "{}", reply.text);
    fleet.world.hub.justiciar_reports()
}

/// On 2026-12-15 the hub refused three of jarvis's hour-long train rounds in a row (too large,
/// another policy, a check listed twice), and each refusal reached only the daemon log. The
/// first refusal of evidence now files a justiciar ticket that quotes it.
#[test]
fn evidence_the_hub_refuses_files_a_justiciar_ticket() {
    let refusal = "/tips/shared: train evidence does not match the current policy or verifier: \
                   it requires oracle:x more than once";
    let reports = refused_evidence_reports(refusal);
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert_eq!(reports[0].subject, "train-evidence:linux");
    assert!(
        reports[0].details.contains(refusal),
        "{}",
        reports[0].details
    );
}

/// A lease that another writer took over is the train moving on, not a fault.
#[test]
fn a_lost_lease_at_the_evidence_post_files_nothing() {
    let reports = refused_evidence_reports("/tips/shared: another writer holds the train lease");
    assert!(reports.is_empty(), "{reports:?}");
}

#[path = "train_idle.rs"]
mod idle;
#[path = "train_nightly.rs"]
mod nightly;
#[path = "train_witnesses.rs"]
mod witnesses;

/// A round posts to the hub as it starts, so upkeep sees that a round is under way before it
/// reports its end. The final evidence still lands after the post.
#[test]
fn a_round_posts_that_it_is_under_way_and_still_lands_its_evidence() {
    let fleet = Fleet::new();
    let mut verifier = fleet.local();
    let selected = verifier.next_candidate(&fleet.linux).unwrap().unwrap();
    fleet
        .world
        .work
        .set_checks(&selected.commit, vec![check("portable", 'a')]);
    verifier.verify_selected(&fleet.linux, &selected).unwrap();
    let progress = journal::report(&fleet.db.lock().unwrap(), None, NOW)
        .unwrap()
        .unwrap()
        .progress
        .remove(0);
    assert!(progress.posted_at.is_some());
    assert_eq!((progress.required, progress.passed), (1, 1));
    assert_eq!(progress.last_round.unwrap().error, None);
}
