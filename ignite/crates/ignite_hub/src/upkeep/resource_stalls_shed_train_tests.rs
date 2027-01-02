//! A machine gives a build ticket back for the active release train's repair after 2 minutes.
//!
//! On December 23 the repair of train 34 waited 18.7 minutes of its 30-minute repair window for
//! a build slot, because upkeep first freed one after 15 minutes.

use std::collections::BTreeMap;

use ignite_core::tipround::shared::train::{ExclusionConflict, Phase, Pin, Record, TrainId};
use ignite_store::hub::train::repairs;

use super::*;

const MACHINES: [&str; 2] = ["m-jarvis", "m-multivac"];

/// A repair ticket of train 1, which is in `phase`.
fn train_repair(conn: &mut Connection, phase: Phase) -> TicketId {
    let id = create_ticket(
        conn,
        TicketFields {
            title: Some("Repair the release".to_owned()),
            labels: Some(vec![repairs::LABEL.to_owned()]),
            allocation: Some(Some(300)),
            ..TicketFields::default()
        },
        None,
    );
    let pin = Pin {
        train: TrainId(1),
        generation: 1,
        head: "bbbb".parse().unwrap(),
    };
    let record = Record {
        pin: pin.clone(),
        expected_master: "aaaa".parse().unwrap(),
        cutoff: at(0),
        cut: pin.head.clone(),
        started_at: at(0),
        phase,
        blocked: None,
        verification_blocks: BTreeMap::new(),
        broken_build: None,
        first_failure_at: Some(at(0)),
        defer_at: Some(at(30)),
        escalate_at: at(360),
        exclusion_conflict: None,
        owed: Vec::new(),
        retired: false,
    };
    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .unwrap();
    tx.execute(
        "INSERT INTO train_records(id,record_json) VALUES (1,?1)",
        [serde_json::to_string(&record).unwrap()],
    )
    .unwrap();
    let repair = repairs::Repair {
        cause: repairs::Cause::Unattributed,
        landing: None,
        original_authors: BTreeMap::new(),
        evidence: vec![repairs::Sighting {
            pin: pin.clone(),
            platform: Os::Macos,
            result: None,
            attribution: None,
            infrastructure: None,
            no_verdict: false,
            listing_output: None,
        }],
        staging_since: None,
    };
    repairs::save(&tx, pin.train, &id, &repair).unwrap();
    tx.commit().unwrap();
    id
}

fn held(conn: &mut Connection, title: &str, allocation: u32, session: &str, at: u32) -> TicketId {
    let id = create_ticket(
        conn,
        TicketFields {
            title: Some(title.to_owned()),
            body: Some("Edit `app/src/held.rs`".to_owned()),
            allocation: Some(Some(allocation)),
            ..TicketFields::default()
        },
        None,
    );
    claim_on(conn, &id, "m-jarvis", session, at);
    id
}

fn landing(conn: &Connection, id: &TicketId, session: &str) {
    conn.execute(
        "INSERT INTO workers (machine, session, app, role, state, ticket, command,
                              command_running, state_since)
         VALUES ('m-jarvis', ?1, 'claude', 'worker', 'working', ?2, 'land L-1', 1, ?3)",
        params![session, id.as_str(), at(0).to_string()],
    )
    .unwrap();
}

fn waiting(repair: &TicketId) -> MachineSnapshot {
    MachineSnapshot {
        next_ticket: Some(repair.clone()),
        start_block: Some(StartBlock::Trees),
        start_reason: Some(format!(
            "{repair} {BUILD_SLOT_WAIT} on jarvis: no slot available to tickets (10 configured)"
        )),
        idle_workers: 1,
        ready_tickets: 1,
        ..healthy()
    }
}

fn orders(conn: &Connection) -> Vec<Option<Vec<TicketId>>> {
    MACHINES
        .iter()
        .map(|m| shed::take(conn, m).unwrap().map(|order| order.only))
        .collect()
}

#[test]
fn a_train_repair_gets_one_ordinary_ticket_back_after_two_minutes() {
    let mut conn = hub::open_in_memory().unwrap();
    let mut upkeep = Upkeep::new(None).unwrap();
    for m in MACHINES {
        machine(&conn, m, Os::Macos);
    }
    let old = held(&mut conn, "Old", 100, "cli-1", 1);
    let new = held(&mut conn, "New", 200, "cli-2", 2);
    let ends = held(&mut conn, "Landing", 100, "cli-3", 3);
    landing(&conn, &ends, "cli-3");
    held(&mut conn, "P0", 300, "cli-4", 4);
    held(&mut conn, "A person's", 100, "local_5", 5);
    let other = held(&mut conn, "Elsewhere", 100, "cli-6", 6);
    claim_on(&conn, &other, "m-multivac", "cli-6", 6);
    let repair = train_repair(&mut conn, Phase::Repairing);

    for m in MACHINES {
        record(&conn, m, 10..=11, waiting(&repair));
    }
    upkeep.pass(&mut conn, at(11)).unwrap();
    assert_eq!(orders(&conn), [None, None], "one minute is too early");

    for m in MACHINES {
        record(&conn, m, 12..=12, waiting(&repair));
    }
    upkeep.pass(&mut conn, at(12)).unwrap();
    assert_eq!(
        orders(&conn),
        [Some(vec![new, old]), None],
        "one machine gives back a ticket that is neither P0, landing nor a person's"
    );

    // The first machine freed nothing, so three minutes later upkeep orders again.
    for m in MACHINES {
        record(&conn, m, 13..=15, waiting(&repair));
    }
    upkeep.pass(&mut conn, at(14)).unwrap();
    assert_eq!(orders(&conn), [None, None]);
    upkeep.pass(&mut conn, at(15)).unwrap();
    assert!(orders(&conn)[0].is_some());
}

#[test]
fn a_machine_with_only_p0_and_landing_tickets_gives_none_back() {
    let mut conn = hub::open_in_memory().unwrap();
    let mut upkeep = Upkeep::new(None).unwrap();
    machine(&conn, "m-jarvis", Os::Macos);
    let ends = held(&mut conn, "Landing", 100, "cli-1", 1);
    landing(&conn, &ends, "cli-1");
    held(&mut conn, "P0", 1000, "cli-2", 2);
    let repair = train_repair(&mut conn, Phase::Verifying);
    record(&conn, "m-jarvis", 10..=30, waiting(&repair));
    upkeep.pass(&mut conn, at(30)).unwrap();
    assert_eq!(orders(&conn), [None, None]);
}

#[test]
fn a_repair_whose_train_has_shipped_takes_nothing_back_after_two_minutes() {
    let mut conn = hub::open_in_memory().unwrap();
    machine(&conn, "m-jarvis", Os::Macos);
    held(&mut conn, "Ordinary", 100, "cli-1", 1);
    let repair = train_repair(&mut conn, Phase::Complete);
    record(&conn, "m-jarvis", 10..=12, waiting(&repair));
    Upkeep::new(None).unwrap().pass(&mut conn, at(12)).unwrap();
    assert_eq!(orders(&conn), [None, None]);
}

/// The ticket that must resolve a conflicting exclusion holds the train like its repair does.
#[test]
fn the_owner_of_a_conflicting_exclusion_gets_a_ticket_back_after_two_minutes() {
    let mut conn = hub::open_in_memory().unwrap();
    machine(&conn, "m-jarvis", Os::Macos);
    let ordinary = held(&mut conn, "Ordinary", 100, "cli-1", 1);
    train_repair(&mut conn, Phase::Verifying);
    let fields = TicketFields {
        title: Some("Owner".to_owned()),
        ..TicketFields::default()
    };
    let owner = create_ticket(&mut conn, fields, None);
    let conflict = ExclusionConflict {
        source: "cccc".parse().unwrap(),
        head: "bbbb".parse().unwrap(),
        owner: owner.clone(),
        reason: "later work changed the same lines".to_owned(),
        recheck: None,
    };
    conn.execute(
        "UPDATE train_records
         SET record_json = json_set(record_json, '$.exclusion_conflict', json(?1))",
        [serde_json::to_string(&conflict).unwrap()],
    )
    .unwrap();
    record(&conn, "m-jarvis", 10..=12, waiting(&owner));
    Upkeep::new(None).unwrap().pass(&mut conn, at(12)).unwrap();
    assert_eq!(orders(&conn)[0], Some(vec![ordinary]));
}
