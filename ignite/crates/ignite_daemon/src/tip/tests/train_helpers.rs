//! A train's portable batches are leased by the hub to any canonical host or `[train] helpers`
//! machine that asks, and the canonical host finishes whatever a lost helper leaves.

use super::*;
use ignite_core::tipround::shared::train::portable::LEASE_SECONDS;
use std::sync::atomic::{AtomicBool, Ordering};

const HELPER: &str = "helper";

/// A check of the portable family `family`.
fn portable(family: &str, hash: char) -> TipCheck {
    let mut check = check(family, hash);
    check.check = name(&format!("{family}:{family}"));
    check.key.check = check.check.clone();
    check.family = family.into();
    check
}

/// A fleet whose train is verified on Linux alone, with two portable families at the cut and a
/// third machine, `helper`, which `[train] helpers` names when `with_helper` is set.
fn fleet(with_helper: bool) -> (Fleet, Context) {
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

fn owner_round(fleet: &Fleet) -> TipOutcome {
    fleet.local().round(&fleet.linux, 0).unwrap().unwrap().1
}

#[test]
fn a_train_with_a_helper_finishes_its_portable_batches_on_both_hosts() {
    let (fleet, helper) = fleet(true);
    when_the_owner_starts(&fleet, &helper, |verifier, ctx| {
        let (_, outcome) = verifier.round(ctx, 0).unwrap().unwrap();
        assert_eq!(outcome, TipOutcome::TrainChecked);
    });
    // The helper ran the family the owner had not claimed, so the owner's first round waits for
    // nothing but the next lookup of its results.
    assert!(matches!(owner_round(&fleet), TipOutcome::Waiting { .. }));
    assert_eq!(owner_round(&fleet), TipOutcome::TrainChecked);
    assert_eq!(fleet.active().phase, Phase::Promoting);
    let runs = runners(&fleet);
    assert_eq!(runs.len(), 2, "{runs:?}");
    let machines: BTreeSet<_> = runs.iter().map(|(_, machine)| machine.as_str()).collect();
    assert_eq!(machines, ["m-1", "m-3"].into(), "{runs:?}");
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
    assert!(matches!(owner_round(&fleet), TipOutcome::Waiting { .. }));
    let selected = taken
        .lock()
        .unwrap()
        .take()
        .expect("the helper took a batch");
    assert!(selected.portable);
    assert!(runners(&fleet).iter().all(|(_, machine)| machine == "m-1"));

    fleet.world.clock.advance(LEASE_SECONDS + 1.0);
    assert_eq!(owner_round(&fleet), TipOutcome::TrainChecked);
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
