//! Epic queues: the weights their places give, and the hand-offs those weights lead to.

use std::collections::BTreeMap;

use rusqlite::Connection;
use serde_json::{Value, json};

use ignite_core::epic_queue::{EpicQueue, Position};
use ignite_core::fleet::FleetSettings;
use ignite_core::ids::TicketId;
use ignite_store::StoreError;
use ignite_store::hub::{batch, epic_queues, fleet_settings, tickets};

use super::super::tests::{open, register, start};
use super::{ask, write};

fn edit(
    conn: &mut Connection,
    change: impl FnOnce(&mut EpicQueue),
) -> ignite_store::Result<FleetSettings> {
    let mut settings = fleet_settings::settings(conn).unwrap();
    let queues = settings.queues.get_or_insert_default();
    change(queues.entry("sets".to_owned()).or_insert(EpicQueue {
        top: 8000,
        step: 75,
        floor: 500,
        level: None,
        places: Vec::new(),
    }));
    let version = settings.version;
    match fleet_settings::put(conn, version, settings, "test", start())? {
        fleet_settings::PutOutcome::Stored(settings) => Ok(settings),
        fleet_settings::PutOutcome::Conflict(_) => panic!("conflict"),
    }
}

/// Five epics with two tickets each: `E0` and `E4` in the first place of the queue `sets`, then
/// `E1`, `E2` and `E3`. `E2` is parked.
pub(super) fn queued_hub() -> (Connection, Vec<TicketId>) {
    let mut conn = open();
    register(&mut conn);
    let mut ops: Vec<Value> = [900, 800, 0, 700, 600]
        .into_iter()
        .enumerate()
        .map(|(n, allocation)| {
            json!({"op":"create","fields":{"type":"epic","title":format!("Set {n}"),
                                           "allocation":allocation}})
        })
        .collect();
    for n in 0..10 {
        let parent = format!("${}", n % 5);
        ops.push(json!({"op":"create","parent":parent,"fields":{"title":"Card batch"}}));
    }
    let ids = write(&mut conn, &json!(ops));
    conn.execute(
        "UPDATE tickets SET status = 'open', cores = 0.1, body = 'Edit `docs/guide.md`'",
        [],
    )
    .unwrap();
    let epics = ids[..5].to_vec();
    edit(&mut conn, |queue| {
        for epic in &epics[..4] {
            queue.add(epic, &Position::Last).unwrap();
        }
        let beside = Position::Beside(epics[0].clone());
        queue.add(&epics[4], &beside).unwrap();
    })
    .unwrap();
    (conn, epics)
}

/// The weight in force for each of `epics`, `None` for one that takes no place.
pub(super) fn weights(conn: &Connection, epics: &[TicketId]) -> Vec<Option<u32>> {
    let settings = fleet_settings::settings(conn).unwrap();
    let list = epic_queues::list(conn, &settings).unwrap();
    let by_epic: BTreeMap<_, _> = list.iter().map(|m| (&m.epic, m.weight)).collect();
    epics.iter().map(|epic| by_epic[epic]).collect()
}

pub(super) fn update(conn: &mut Connection, id: &TicketId, set: &Value) -> Result<(), String> {
    let body = serde_json::from_value(json!({"ops": [{"op":"update","id":id,"set":set}]})).unwrap();
    match batch::apply(conn, &body, "test", "", start()) {
        Ok(batch::BatchOutcome::Applied(_)) => Ok(()),
        Err(StoreError::Rejected(message)) => Err(message),
        other => panic!("{other:?}"),
    }
}

fn own(conn: &Connection, id: &TicketId) -> Option<u32> {
    tickets::load(conn, id.as_str())
        .unwrap()
        .unwrap()
        .allocation
}

#[test]
fn closing_the_first_epics_moves_every_later_weight_up_with_no_edit() {
    let (mut conn, epics) = queued_hub();
    let version = fleet_settings::settings(&conn).unwrap().version;
    // Epic 2 is parked and takes no place. Epics 0 and 4 share one.
    let at = |weights: [u32; 5]| weights.map(|n| (n > 0).then_some(n)).to_vec();
    assert_eq!(weights(&conn, &epics), at([8000, 6000, 0, 4500, 8000]));
    update(&mut conn, &epics[0], &json!({"status": "closed"})).unwrap();
    assert_eq!(weights(&conn, &epics), at([0, 6000, 0, 4500, 8000]));
    update(&mut conn, &epics[4], &json!({"status": "closed"})).unwrap();
    assert_eq!(weights(&conn, &epics), at([0, 8000, 0, 6000, 0]));
    // Releasing the parked epic puts it in its place.
    update(&mut conn, &epics[2], &json!({"allocation": null})).unwrap();
    assert_eq!(weights(&conn, &epics), at([0, 8000, 6000, 4500, 0]));
    assert_eq!(fleet_settings::settings(&conn).unwrap().version, version);
    assert!(epics.iter().all(|epic| own(&conn, epic).is_none()));
}

#[test]
fn workers_follow_the_weights_of_the_places() {
    let (mut conn, epics) = queued_hub();
    let taken: Vec<String> = (1..=8)
        .map(|n| {
            let ticket = ask(&mut conn, n).1;
            let ticket = ticket["ticket"].as_str().unwrap();
            ticket.split('.').next().unwrap().to_owned()
        })
        .collect();
    let count =
        |epic: &TicketId, taken: &[String]| taken.iter().filter(|id| *id == epic.as_str()).count();
    // The two epics at 8000 come first, then 6000, then 4500. The parked one gets nothing.
    assert_eq!(count(&epics[1], &taken[..2]), 0);
    assert_eq!(taken[2], epics[1].as_str());
    assert_eq!(taken[3], epics[3].as_str());
    assert_eq!(count(&epics[2], &taken), 0);
    assert!(ask(&mut conn, 9).1.is_null());
}

#[test]
fn a_queued_epic_takes_no_weight_of_its_own_and_keeps_its_weight_when_it_leaves() {
    let (mut conn, epics) = queued_hub();
    let refused = update(&mut conn, &epics[1], &json!({"allocation": 9000})).unwrap_err();
    assert!(refused.contains("in the queue `sets`"), "{refused}");
    update(&mut conn, &epics[1], &json!({"allocation": 0})).unwrap();
    assert_eq!(weights(&conn, &epics)[1], None);
    assert_eq!(weights(&conn, &epics)[3], Some(6000));
    edit(&mut conn, |queue| assert!(queue.remove(&epics[3]))).unwrap();
    assert_eq!(own(&conn, &epics[3]), Some(6000));
    update(&mut conn, &epics[3], &json!({"allocation": 9000})).unwrap();
    // A client from before queues writes the settings back without them.
    let mut old = fleet_settings::settings(&conn).unwrap();
    old.queues = None;
    let version = old.version;
    fleet_settings::put(&mut conn, version, old, "test", start()).unwrap();
    assert_eq!(weights(&conn, &epics[..1]), [Some(8000)]);
}

#[test]
fn closing_the_first_epic_leaves_a_level_epic_and_the_new_first_both_at_top() {
    let (mut conn, epics) = queued_hub();
    edit(&mut conn, |queue| {
        queue.add(&epics[4], &Position::LevelWithFirst).unwrap();
    })
    .unwrap();
    let version = fleet_settings::settings(&conn).unwrap().version;
    let settings = fleet_settings::settings(&conn).unwrap();
    let list = epic_queues::list(&conn, &settings).unwrap();
    assert_eq!(list[0].epic, epics[4]);
    assert_eq!(list[0].note.as_deref(), Some("level with the first"));
    assert_eq!(
        weights(&conn, &epics),
        [Some(8000), Some(6000), None, Some(4500), Some(8000)]
    );
    update(&mut conn, &epics[0], &json!({"status": "closed"})).unwrap();
    assert_eq!(
        weights(&conn, &epics),
        [None, Some(8000), None, Some(6000), Some(8000)]
    );
    assert_eq!(fleet_settings::settings(&conn).unwrap().version, version);
    // An older client writes the queue back without `level`.
    let mut old = fleet_settings::settings(&conn).unwrap();
    old.queues
        .as_mut()
        .unwrap()
        .get_mut("sets")
        .unwrap()
        .level = None;
    let version = old.version;
    fleet_settings::put(&mut conn, version, old, "test", start()).unwrap();
    assert_eq!(
        fleet_settings::settings(&conn).unwrap().queues.unwrap()["sets"].level,
        Some(vec![epics[4].clone()])
    );
    // An older client that also puts the level epic in `places` is refused.
    let mut duplicate = fleet_settings::settings(&conn).unwrap();
    let sets = duplicate.queues.as_mut().unwrap().get_mut("sets").unwrap();
    sets.level = None;
    sets.places.push(vec![epics[4].clone()]);
    let version = duplicate.version;
    let refused = fleet_settings::put(&mut conn, version, duplicate, "test", start())
        .unwrap_err()
        .to_string();
    assert!(refused.contains("more than one place"), "{refused}");
}

#[test]
fn a_queue_holds_only_epics_and_its_edits_are_in_the_fleet_history() {
    let (mut conn, epics) = queued_hub();
    let summary = fleet_settings::changes(&conn, 1).unwrap()[0]
        .summary
        .clone();
    let first = format!(
        "queue sets: top 8000, step 75%, floor 500, epics: {} + ",
        epics[0]
    );
    assert!(summary.starts_with(&first), "{summary}");
    let task: TicketId = format!("{}.1", epics[0]).parse().unwrap();
    let refused = edit(&mut conn, |queue| {
        queue.add(&task, &Position::Last).unwrap();
    });
    assert!(refused.unwrap_err().to_string().contains("not an epic"));
}
