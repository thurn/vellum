//! A train's portable batches are leased by the hub to any canonical host or `[train] helpers`
//! machine that asks, and the canonical host finishes whatever a lost helper leaves.

use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

pub(super) const HELPER: &str = "helper";

/// A check of the portable family `family`.
pub(super) fn portable(family: &str, hash: char) -> TipCheck {
    let mut check = check(family, hash);
    check.check = name(&format!("{family}:{family}"));
    check.key.check = check.check.clone();
    check.family = family.into();
    check
}

/// A fleet whose train is verified on Linux alone, with two portable families at the cut and a
/// third machine, `helper`, which `[train] helpers` names when `with_helper` is set.
pub(super) fn fleet(with_helper: bool) -> (Fleet, Context) {
    let mut fleet = Fleet::new();
    if with_helper {
        fleet.linux.config.train.helpers = vec![HELPER.into()];
    }
    let mut policy = Policy::from_config(&fleet.linux.config);
    policy.train_platforms = [Os::Linux].into();
    {
        let conn = fleet.db.lock().unwrap();
        conn.execute(
            "INSERT INTO machines(id,name,os,cores,memory_mb,version,last_seen,train_version)
             VALUES ('m-3',?1,'linux',8,8192,'test',?2,?3)",
            rusqlite::params![
                HELPER,
                NOW.to_string(),
                ignite_core::tipround::shared::train::VERSION
            ],
        )
        .unwrap();
        candidate_round::publish(&conn, &policy).unwrap();
    }
    let mut helper = fleet.linux.clone();
    helper.machine = MachineId::new("m-3").unwrap();
    helper.hub = Arc::new(
        SpyHub::new(fleet.world.hub.clone())
            .with_candidates(fleet.db.clone())
            .with_clock(fleet.world.clock.clone())
            .with_verifier(helper.machine.clone()),
    );
    fleet.world.work.set_checks(
        &commit(CUT),
        vec![portable("alpha", 'a'), portable("beta", 'b')],
    );
    (fleet, helper)
}

/// Calls `act` with the helper's verifier once, when the canonical host starts the batches of
/// its first family, after its claim of that family's batch.
fn when_the_owner_starts(
    fleet: &Fleet,
    helper: &Context,
    act: impl Fn(&mut TipVerifier, &Context) + Send + Sync + 'static,
) {
    let once = Arc::new(AtomicBool::new(false));
    let (work, ctx) = (fleet.world.work.clone(), helper.clone());
    let hook: fake::BeforeBatches = Arc::new(move || {
        if !once.swap(true, Ordering::SeqCst) {
            act(
                &mut TipVerifier::new(work.clone(), "test").with_host(HELPER),
                &ctx,
            );
        }
    });
    let mut hooks = fleet.world.work.before_batches.lock().unwrap();
    hooks.insert("alpha".into(), hook.clone());
    hooks.insert("beta".into(), hook);
}

/// Which machine ran each family.
fn runners(fleet: &Fleet) -> Vec<(String, String)> {
    let mut runs: Vec<_> = fleet
        .world
        .work
        .runs()
        .into_iter()
        .flat_map(|(machine, _, checks, _)| {
            checks
                .into_iter()
                .map(move |check| (check.family().to_owned(), machine.to_string()))
        })
        .collect();
    runs.sort();
    runs
}

pub(super) fn owner_round(fleet: &Fleet) -> TipOutcome {
    fleet.local().round(&fleet.linux, 0).unwrap().unwrap().1
}

#[test]
fn a_train_with_a_helper_finishes_its_portable_batches_on_both_hosts() {
    let (fleet, helper) = fleet(true);
    when_the_owner_starts(&fleet, &helper, |verifier, ctx| {
        let (_, outcome) = verifier.round(ctx, 0).unwrap().unwrap();
        assert_eq!(outcome, TipOutcome::TrainChecked);
    });
    // The helper ran the family the owner had not claimed, and the owner's round finds its
    // results after its own batches, so one round gives every obligation a verdict.
    assert_eq!(owner_round(&fleet), TipOutcome::TrainChecked);
    assert_eq!(fleet.active().phase, Phase::Promoting);
    let runs = runners(&fleet);
    assert_eq!(runs.len(), 2, "{runs:?}");
    let machines: BTreeSet<_> = runs.iter().map(|(_, machine)| machine.as_str()).collect();
    assert_eq!(machines, ["m-1", "m-3"].into(), "{runs:?}");
}

/// With one CPU minute per slice, either family first in its entirety leaves the helper
/// idle. Each slice fits one fast and one slow check. The helper joins the first slice.
#[test]
fn full_validation_shares_the_first_slice_across_families() {
    let (mut fleet, mut helper) = fleet(true);
    for ctx in [&mut fleet.linux, &mut helper] {
        ctx.config.train.deadline_minutes = 0;
        ctx.config.tip.claim_seconds = 20.0;
    }
    let mut policy = Policy::from_config(&fleet.linux.config);
    policy.train_platforms = [Os::Linux].into();
    candidate_round::publish(&fleet.db.lock().unwrap(), &policy).unwrap();

    let slow = portable("alpha", 'a');
    let mut next = portable("alpha", 'b');
    next.check = name("alpha:next");
    next.key.check = next.check.clone();
    let fast = portable("beta", 'c');
    let mut last = portable("beta", 'd');
    last.check = name("beta:last");
    last.key.check = last.check.clone();
    let checks = vec![slow, next, fast, last];
    *fleet.world.work.scoring.lock().unwrap() = Some(crate::checks::Scoring {
        areas: Vec::new(),
        checks: checks
            .iter()
            .zip([40., 40., 20., 20.])
            .map(|(c, cost)| super::selection::scored(c, 1., cost))
            .collect(),
    });
    fleet.world.work.set_checks(&commit(CUT), checks.clone());
    when_the_owner_starts(&fleet, &helper, |verifier, ctx| {
        let (_, outcome) = verifier
            .round(ctx, 0)
            .unwrap()
            .expect("a batch for the helper");
        assert_eq!(outcome, TipOutcome::TrainChecked);
    });
    assert_eq!(owner_round(&fleet), TipOutcome::TrainChecked);
    assert_eq!(
        runners(&fleet),
        [
            ("alpha".into(), "m-1".into()),
            ("alpha".into(), "m-3".into()),
            ("beta".into(), "m-1".into()),
            ("beta".into(), "m-1".into()),
        ]
    );
    let record = fleet.active();
    assert_eq!(record.phase, Phase::Promoting);
    let evidence = journal::evidence_with_deferred(&fleet.db.lock().unwrap(), &record.pin).unwrap();
    assert!(evidence[0].deferred.is_empty());
    assert_eq!(evidence[0].passed.len(), checks.len());
    for check in checks {
        assert!(evidence[0].passed.contains(&check.key));
    }
}

#[test]
fn the_canonical_host_finishes_the_batch_of_a_helper_that_disappeared() {
    let (fleet, helper) = fleet(true);
    let taken = Arc::new(Mutex::new(None));
    let kept = taken.clone();
    when_the_owner_starts(&fleet, &helper, move |verifier, ctx| {
        // The helper leases a batch and goes offline before it runs it.
        *kept.lock().unwrap() = verifier.portable_candidate(ctx);
    });
    // The owner's round finds no result for the helper's batch, so it runs those checks itself
    // before it reports, and the train does not wait for the lease to lapse.
    assert_eq!(owner_round(&fleet), TipOutcome::TrainChecked);
    let selected = taken
        .lock()
        .unwrap()
        .take()
        .expect("the helper took a batch");
    assert!(selected.portable);
    assert_eq!(fleet.active().phase, Phase::Promoting);
    let runs = runners(&fleet);
    assert_eq!(runs.len(), 2, "{runs:?}");
    assert!(runs.iter().all(|(_, machine)| machine == "m-1"), "{runs:?}");
    // The helper's lease is gone: another machine finished its batch.
    let pin = selected.pin.unwrap();
    for family in ["alpha", "beta"] {
        let renew = Action::PortableRenew {
            pin: pin.clone(),
            family: family.into(),
            batch: 0,
        };
        assert!(train::send(&helper, renew).is_err());
    }
}

#[test]
fn without_helpers_the_owner_runs_every_portable_batch() {
    let (fleet, helper) = fleet(false);
    when_the_owner_starts(&fleet, &helper, |verifier, ctx| {
        assert_eq!(verifier.portable_candidate(ctx), None);
        assert_eq!(verifier.round(ctx, 0).unwrap(), None);
    });
    assert_eq!(owner_round(&fleet), TipOutcome::TrainChecked);
    assert_eq!(fleet.active().phase, Phase::Promoting);
    let runs = runners(&fleet);
    assert_eq!(runs.len(), 2, "{runs:?}");
    assert!(runs.iter().all(|(_, machine)| machine == "m-1"), "{runs:?}");
    let take = Action::PortableTake {
        families: Vec::new(),
    };
    assert!(train::send(&helper, take).is_err());
}

/// A helper fails a portable check. The owner's round finds the stored failure after its own
/// batches and runs the check again there, so the failure is confirmed and the generation
/// reaches repairing after that one round. On release train 8 such failures were confirmed one
/// round later, and three extra rounds took 32 minutes.
#[test]
fn a_generation_whose_helper_found_a_failure_reaches_repairing_after_one_round() {
    let (fleet, helper) = fleet(true);
    let cut = commit(CUT);
    for family in ["alpha", "beta"] {
        fleet
            .world
            .work
            .set_outcome(&cut, &name(&format!("{family}:{family}")), Outcome::Fail);
    }
    when_the_owner_starts(&fleet, &helper, |verifier, ctx| {
        let (_, outcome) = verifier.round(ctx, 0).unwrap().unwrap();
        assert_eq!(outcome, TipOutcome::TrainChecked);
    });
    assert!(matches!(owner_round(&fleet), TipOutcome::Failed { .. }));
    assert_eq!(fleet.active().phase, Phase::Repairing);
    let runs = runners(&fleet);
    // The owner ran its own family, the helper the other, and the owner ran the helper's
    // failure again.
    assert_eq!(runs.len(), 3, "{runs:?}");
    let by_helper: Vec<_> = runs
        .iter()
        .filter(|(_, machine)| machine == "m-3")
        .collect();
    assert_eq!(by_helper.len(), 1, "{runs:?}");
    assert!(
        runs.contains(&(by_helper[0].0.clone(), "m-1".to_owned())),
        "{runs:?}"
    );
}

/// A helper's run can change its checks' input hashes, and its results are then stored under
/// hashes the owner did not list. The owner lists the families again and takes them.
#[test]
fn the_owner_takes_a_helpers_pass_stored_under_a_new_input_hash() {
    let (fleet, helper) = fleet(true);
    let tip = commit(CUT);
    let rehashed = vec![portable("alpha", 'c'), portable("beta", 'd')];
    let (work, at, new) = (fleet.world.work.clone(), tip, rehashed.clone());
    when_the_owner_starts(&fleet, &helper, move |verifier, ctx| {
        work.set_checks(&at, new.clone());
        let (_, outcome) = verifier.round(ctx, 0).unwrap().unwrap();
        assert_eq!(outcome, TipOutcome::TrainChecked);
    });
    assert_eq!(owner_round(&fleet), TipOutcome::TrainChecked);
    let record = fleet.active();
    assert_eq!(record.phase, Phase::Promoting);
    let evidence = journal::evidence(&fleet.db.lock().unwrap(), &record.pin).unwrap();
    let keys: HashSet<_> = rehashed.into_iter().map(|check| check.key).collect();
    assert_eq!(
        evidence[0].passed.iter().cloned().collect::<HashSet<_>>(),
        keys
    );
    assert_eq!(runners(&fleet).len(), 2, "each check runs once");
}

#[test]
fn a_canonical_host_outside_the_roster_yields_its_sweep_to_portable_work() {
    let (mut fleet, _) = fleet(true);
    fleet.windows.config.train.helpers = vec![HELPER.into()];
    when_the_owner_starts(&fleet, &fleet.windows, |verifier, ctx| {
        let mut peer = TipVerifier::new(verifier.work.clone(), "test").with_host("windows");
        assert_eq!(peer.canonical_platform(ctx), Some(Os::Windows));
        // A sweep that lists a costly family whole leaves the batch to another machine.
        assert_eq!(peer.train_waiting_for(ctx, false), None);
        assert_eq!(peer.train_waiting(ctx), Some(commit(CUT)));
        assert_eq!(
            peer.round(ctx, 0).unwrap().unwrap().1,
            TipOutcome::TrainChecked
        );
    });
    assert_eq!(owner_round(&fleet), TipOutcome::TrainChecked);
    assert!(runners(&fleet).iter().any(|(_, machine)| machine == "m-2"));
}

#[test]
fn train_waiting_skips_portable_take_without_a_verifying_train() {
    let check_case = |active_promoting: bool| {
        let (fleet, _) = fleet(true);
        let log = Arc::new(Mutex::new(Vec::new()));
        let mut peer_ctx = if active_promoting {
            fleet.linux.clone()
        } else {
            fleet.windows.clone()
        };
        let host = if active_promoting { "linux" } else { "windows" };
        peer_ctx.hub = Arc::new(
            SpyHub::new(fleet.world.hub.clone())
                .with_candidates(fleet.db.clone())
                .recording_candidates(log.clone())
                .with_clock(fleet.world.clock.clone())
                .with_verifier(peer_ctx.machine.clone()),
        );
        if active_promoting {
            assert_eq!(owner_round(&fleet), TipOutcome::TrainChecked);
            assert_eq!(fleet.active().phase, Phase::Promoting);
        } else {
            let staging_ref = peer_ctx.config.repository.staging.clone();
            fleet.world.git.set_tip(&staging_ref, fleet.world.master());
        }
        let peer = TipVerifier::new(fleet.world.work.clone(), "test").with_host(host);
        assert_eq!(peer.train_waiting(&peer_ctx), None);
        let portable_asks = log
            .lock()
            .unwrap()
            .iter()
            .filter(|cmd| {
                matches!(
                    cmd,
                    ignite_core::tipround::shared::Command::Train(req)
                        if matches!(req.action, Action::PortableTake { .. } | Action::Show)
                )
            })
            .count();
        assert_eq!(
            portable_asks, 0,
            "active_promoting={active_promoting}: should not ask for portable work"
        );
    };
    check_case(false);
    check_case(true);
}
