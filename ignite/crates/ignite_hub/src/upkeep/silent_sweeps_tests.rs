use ignite_core::config::Os;
use ignite_core::protocol::tickets::{BatchRequest, Operation, Status};
use ignite_core::tipround::native::Schedule;
use ignite_core::tipround::shared::Policy;
use ignite_store::hub::{batch, candidate_round, open_in_memory, tickets};

use super::*;

fn at(days: f64) -> Timestamp {
    Timestamp::EPOCH.plus_seconds(days * 86_400.0)
}

/// A hub with one daily sweep, whose saved row `change` edits.
fn hub(change: impl FnOnce(&mut ignite_core::tipround::native::Coverage)) -> Connection {
    let conn = open_in_memory().unwrap();
    let mut policy = Policy::default();
    policy.candidate.enabled = true;
    let schedule = Schedule {
        cloud: false,
        reserved: false,
        family: "corpus".into(),
        platform: Os::Linux,
        host: Some("cygnus".into()),
        hours: 24,
        cpu_minutes: Some(30.0.try_into().unwrap()),
    };
    candidate_round::publish_schedules(&conn, &policy, &[schedule], at(0.0)).unwrap();
    let mut row = native::active(&conn).unwrap().remove(0);
    change(&mut row);
    conn.execute(
        "UPDATE native_coverage SET snapshot=?1",
        [serde_json::to_string(&row).unwrap()],
    )
    .unwrap();
    conn
}

/// The home page told a person to fix three sweeps that were days late, and agents worked about
/// 36 tickets for late ones. A late sweep that has not run, or that gives results, needs nobody.
#[test]
fn a_late_sweep_files_nothing() {
    let mut idle = hub(|_| ());
    assert!(file(&mut idle, at(30.0)).unwrap().is_empty());
    let mut slow = hub(|row| {
        for day in 0..9 {
            let day = f64::from(day);
            row.count_attempt(day % 2.0 == 0.0, at(day), at(day + 0.1));
        }
    });
    assert!(file(&mut slow, at(30.0)).unwrap().is_empty());
}

#[test]
fn a_sweep_without_results_for_three_days_pauses_until_its_one_ticket_closes() {
    let mut conn = hub(|row| {
        for day in 0..3 {
            let day = f64::from(day);
            row.count_attempt(false, at(day), at(day + 0.1));
        }
        row.unfinished = Some("the build of `client` failed".into());
    });
    assert!(file(&mut conn, at(2.9)).unwrap().is_empty());
    let filed = file(&mut conn, at(3.0)).unwrap();
    assert_eq!(filed.len(), 1);
    let id = filed[0].ticket.clone();
    let ticket = tickets::load(&conn, &id).unwrap().unwrap();
    assert_eq!((ticket.priority, ticket.status), (2, Status::Open));
    assert!(
        ticket.body.contains("the build of `client` failed"),
        "{}",
        ticket.body
    );
    assert!(!ticket.labels.iter().any(|label| label == "needs:person"));
    assert!(native::active(&conn).unwrap()[0].paused.is_some());
    assert!(file(&mut conn, at(9.0)).unwrap().is_empty());

    let close = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![Operation::Close {
            id,
            reason: "Made its checks smaller".into(),
            include_ready: false,
        }],
    };
    batch::apply(&mut conn, &close, "cli-worker", "m-1", at(9.0)).unwrap();
    assert!(file(&mut conn, at(9.1)).unwrap().is_empty());
    let row = native::active(&conn).unwrap().remove(0);
    assert_eq!((row.paused, row.fruitless, row.due), (None, 0, at(9.1)));
}
