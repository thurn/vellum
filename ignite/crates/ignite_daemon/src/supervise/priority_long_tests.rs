//! Where the commands of a justiciar ticket's `ignite test` go once it has gone on for long.

use std::collections::BTreeMap;
use std::sync::Arc;

use ignite_core::fakes::{FakeClock, FakeHub};
use ignite_core::ids::{MachineId, SessionId};
use ignite_core::protocol::emergency::{Allowance, Emergency, EmergencyScope};
use ignite_core::protocol::hub::TrainRepairTarget;
use ignite_core::tipround::shared::train::{Pin, TrainId};
use serde_json::json;

use super::tests::{fix, launcher_at, placing, ticket};
use super::*;

/// `spec` as `verb`, begun at the epoch, starts it to run checks.
fn of_verb(priority: &AgentPriority, spec: &CommandSpec, verb: &str) -> CommandSpec {
    let row = ignite_store::local::rows::Handle {
        id: "T-1".to_owned(),
        verb: verb.to_owned(),
        session: None,
        tree: None,
        state: "running".to_owned(),
        exit: None,
        reply: None,
        started_at: Timestamp::EPOCH.to_string(),
        finished_at: None,
        pid: None,
        executable: None,
        protocol: None,
    };
    handles::upsert(&lock(&priority.trees), &row).unwrap();
    let env = [(HANDLE_VARIABLE, "T-1"), (FAMILY_ENV, "sweeps")];
    CommandSpec {
        env: env.map(|(k, v)| (k.to_owned(), v.to_owned())).to_vec(),
        ..spec.clone()
    }
}

#[test]
fn a_justiciars_test_is_batch_work_once_it_is_long_and_its_builds_stay_urgent() {
    let hub = Arc::new(FakeHub::default());
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let (launcher, build) = launcher_at(&hub, clock.clone());
    let limits = crate::sched::Limits {
        cores: 8,
        reserved: 0,
        tip_build: 0,
        floor: ignite_core::capacity::Floor { batch: 4, tip: 2 },
        one_session: false,
        resources: BTreeMap::new(),
    };
    let host = Arc::new(crate::sched::tests::FakeHost::default());
    let scheduler = crate::sched::Scheduler::new(limits, clock.clone(), host);
    let launcher = launcher.with_scheduler(Arc::new(scheduler));
    let priority = launcher.agent_priority.as_ref().unwrap();
    hub.insert_ticket(ticket(&[JUSTICIAR], &json!({})));
    let urgent = placing(None, Some(Urgency::Emergency));
    let asked = |spec: &CommandSpec| {
        let granted = launcher.grant(spec, false, None, None, &|| false).unwrap();
        let scheduler = launcher.scheduler.as_ref().unwrap();
        scheduler.release(&granted.grant);
        let run = granted.run.unwrap();
        assert!(run.test);
        (granted.class, granted.grant.urgency, run.since)
    };
    for verb in TEST_VERBS {
        let test = of_verb(priority, &build, verb);
        let expected = (Class::Agent, urgent.urgency, Timestamp::EPOCH);
        assert_eq!(asked(&test), expected);
    }
    clock.advance(LONG_RUN_SECONDS);
    for verb in TEST_VERBS {
        let test = of_verb(priority, &build, verb);
        assert_eq!(asked(&test), (Class::Batch, None, Timestamp::EPOCH));
    }
    assert_eq!(priority.place(&build), urgent);
    let land = CommandSpec {
        class: Class::Land,
        ..of_verb(priority, &build, "land")
    };
    assert_eq!(priority.place(&land), urgent);
}

/// An incident's test, and a train repair's, stay urgent however long they take, also when
/// their ticket is a justiciar's too.
#[test]
fn a_long_test_that_is_urgent_for_another_reason_stays_urgent() {
    let hub = Arc::new(FakeHub::default());
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let (launcher, spec) = launcher_at(&hub, clock.clone());
    let priority = launcher.agent_priority.as_ref().unwrap();
    let test = of_verb(priority, &spec, "test");
    clock.advance(LONG_RUN_SECONDS);
    for label in ["incident", TRAIN_ADAPTATION_LABEL, repairs::LABEL] {
        let mut urgent = ticket(&[JUSTICIAR, label], &json!({}));
        urgent.repair_target = RepairTarget::Active(TrainRepairTarget {
            pin: Pin {
                train: TrainId(7),
                generation: 1,
                head: "bbbb".parse().unwrap(),
            },
            source: None,
            defer_at: Timestamp::EPOCH.plus_seconds(7200.0),
        });
        hub.insert_ticket(urgent);
        let emergency = placing(None, Some(Urgency::Emergency));
        assert_eq!(priority.place(&test), emergency, "{label}");
    }
}

#[test]
fn a_justiciars_long_test_stays_urgent_while_the_emergency_lets_its_ticket_land() {
    let hub = Arc::new(FakeHub::default());
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let (launcher, spec) = launcher_at(&hub, clock.clone());
    let priority = launcher.agent_priority.as_ref().unwrap();
    hub.insert_ticket(ticket(&[JUSTICIAR], &json!({})));
    let test = of_verb(priority, &spec, "test");
    clock.advance(LONG_RUN_SECONDS);
    assert_eq!(priority.place(&test).class, Some(Class::Batch));
    let emergency = Emergency {
        ticket: TicketId::new("TJUS1").unwrap(),
        session: SessionId::new("local_j").unwrap(),
        machine: MachineId::new("m-1").unwrap(),
        declared_at: clock.now(),
        renewed_at: clock.now(),
        scope: EmergencyScope::Landings,
        allowed: vec![Allowance {
            ticket: fix(),
            verb: Some("land".to_owned()),
        }],
        until_master_holds: None,
    };
    crate::emergency::keep_in(&lock(&priority.trees), &emergency);
    let urgent = placing(None, Some(Urgency::Emergency));
    assert_eq!(priority.place(&test), urgent);
}
