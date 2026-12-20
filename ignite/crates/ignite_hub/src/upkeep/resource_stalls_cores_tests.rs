use ignite_core::config::Os;
use ignite_core::dispatch_pressure::{BUILD_RAMP_WAIT, RESOURCE_DRAIN_WAIT};
use ignite_core::protocol::machine_state::{MachineSnapshot, StartBlock};
use ignite_store::hub;

use super::{Upkeep, at, healthy, machine, record, ticket};

#[test]
fn idle_workers_when_running_workers_fill_core_budget_do_not_escalate() {
    let mut conn = hub::open_in_memory().unwrap();
    let mut upkeep = Upkeep::new(None).unwrap();
    machine(&conn, "m-cores", Os::Linux);
    let busy = MachineSnapshot {
        idle_workers: 34,
        working_workers: 6,
        ready_tickets: 29,
        start_block: Some(StartBlock::Cores),
        start_reason: Some("Needs 1.6 cores, 0.3 free".to_owned()),
        ..healthy()
    };
    record(&conn, "m-cores", 0..=20, busy.clone());
    assert!(
        upkeep
            .pass(&mut conn, at(20))
            .unwrap()
            .tickets_filed
            .is_empty()
    );

    // If no worker is running at all, a core block still escalates as an idle stall.
    record(
        &conn,
        "m-cores",
        21..=31,
        MachineSnapshot {
            working_workers: 0,
            ..busy
        },
    );
    let filed = upkeep.pass(&mut conn, at(31)).unwrap().tickets_filed;
    assert_eq!(filed.len(), 1);
    assert_eq!(
        ticket(&conn, &filed[0]).title,
        "Workers idle with work on m-cores"
    );
}

#[test]
fn pressure_still_escalates_while_running_workers_fill_core_budget() {
    let mut conn = hub::open_in_memory().unwrap();
    let mut upkeep = Upkeep::new(None).unwrap();
    machine(&conn, "m-cores-pressure", Os::Linux);
    let overloaded = MachineSnapshot {
        idle_workers: 34,
        working_workers: 6,
        ready_tickets: 29,
        queued_cores: 9,
        start_block: Some(StartBlock::Cores),
        start_reason: Some("Needs 1.6 cores, 0.3 free".to_owned()),
        ..healthy()
    };
    record(&conn, "m-cores-pressure", 0..=30, overloaded);
    let filed = upkeep.pass(&mut conn, at(30)).unwrap().tickets_filed;
    assert_eq!(filed.len(), 1);
    assert_eq!(
        ticket(&conn, &filed[0]).title,
        "Oversubscription persisting on m-cores-pressure"
    );
}

#[test]
fn idle_workers_during_an_adaptive_resource_drain_pause_do_not_escalate() {
    let mut conn = hub::open_in_memory().unwrap();
    let mut upkeep = Upkeep::new(None).unwrap();
    machine(&conn, "m-drain", Os::Macos);
    let draining = MachineSnapshot {
        idle_workers: 17,
        working_workers: 3,
        ready_tickets: 39,
        start_block: Some(StartBlock::Pacing),
        start_reason: Some(format!(
            "TYT6C waits for portable {RESOURCE_DRAIN_WAIT} 15 minutes (23.2 minutes pending)"
        )),
        ..healthy()
    };
    record(&conn, "m-drain", 0..=20, draining.clone());
    assert!(
        upkeep
            .pass(&mut conn, at(20))
            .unwrap()
            .tickets_filed
            .is_empty()
    );

    // Pressure alerts still observe samples paused by adaptive resource drain.
    record(
        &conn,
        "m-drain",
        21..=51,
        MachineSnapshot {
            queued_cores: 9,
            ..draining
        },
    );
    let filed = upkeep.pass(&mut conn, at(51)).unwrap().tickets_filed;
    assert_eq!(filed.len(), 1);
    assert_eq!(
        ticket(&conn, &filed[0]).title,
        "Oversubscription persisting on m-drain"
    );
}

#[test]
fn idle_workers_between_build_ticket_handoffs_do_not_escalate() {
    let mut conn = hub::open_in_memory().unwrap();
    let mut upkeep = Upkeep::new(None).unwrap();
    machine(&conn, "m-ramp", Os::Macos);
    let ramping = MachineSnapshot {
        idle_workers: 30,
        working_workers: 6,
        ready_tickets: 3,
        start_block: Some(StartBlock::Pacing),
        start_reason: Some(format!("TZ4MV {BUILD_RAMP_WAIT} in 93 s")),
        ..healthy()
    };
    record(&conn, "m-ramp", 0..=20, ramping.clone());
    assert!(
        upkeep
            .pass(&mut conn, at(20))
            .unwrap()
            .tickets_filed
            .is_empty()
    );

    // When the ramp has run out and the ticket still does not start, the stall is reported.
    record(
        &conn,
        "m-ramp",
        21..=31,
        MachineSnapshot {
            start_block: None,
            start_reason: None,
            ..ramping
        },
    );
    let filed = upkeep.pass(&mut conn, at(31)).unwrap().tickets_filed;
    assert_eq!(filed.len(), 1);
    assert_eq!(
        ticket(&conn, &filed[0]).title,
        "Workers idle with work on m-ramp"
    );
}
