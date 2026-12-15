use ignite_core::explore::AuditRequest;
use ignite_core::ids::TicketId;
use ignite_core::time::Timestamp;

use crate::auth::Writer;

fn ask(cloud: Option<&TicketId>, request: &AuditRequest) -> u16 {
    let mut conn = ignite_store::hub::open_in_memory().unwrap();
    let writer = Writer {
        machine: "cloud-worker".parse().unwrap(),
        actor: "test".to_owned(),
    };
    let body = serde_json::to_vec(request).unwrap();
    super::handle(&mut conn, &writer, cloud, &body, Timestamp::from_millis(0)).status
}

/// A cloud session can read the audit status, which shows whether a night's audit ran in
/// full, but cannot take persistent work or another ticket's nightly allowance. Before, the
/// status was refused with "this worker has no matching nightly ticket".
#[test]
fn a_cloud_session_reads_the_audit_status_but_takes_no_other_work() {
    let held = TicketId::new("AB123".to_owned()).unwrap();
    let other = TicketId::new("CD456".to_owned()).unwrap();
    assert_eq!(ask(Some(&held), &AuditRequest::Status), 200);
    assert_eq!(ask(None, &AuditRequest::Status), 200);
    assert_eq!(
        ask(Some(&held), &AuditRequest::Nightly { ticket: other }),
        403
    );
}

/// A failed nightly batch reported after another commit is promoted still files an owned
/// repair ticket with its pinned commit, replay, and output, records the discovery, and
/// deduplicates repeated identical findings.
#[test]
fn nightly_finish_after_promotion_files_repair_and_records_discovery() {
    use ignite_core::explore::{Audits, Completion};
    use ignite_core::ids::{CheckName, Commit, MachineId};
    use ignite_core::protocol::Outcome;
    use ignite_core::protocol::hub::ExplorationFind;
    use ignite_store::hub::{audits, tickets};

    let mut conn = ignite_store::hub::open_in_memory().unwrap();
    let now = Timestamp::from_millis(1_700_000_000_000);
    let pinned = "1111111111111111111111111111111111111111";
    let promoted = "2222222222222222222222222222222222222222";
    audits::publish(
        &conn,
        &Audits {
            persistent_percent: 10.0,
            ..Audits::default()
        },
    )
    .unwrap();
    conn.execute(
        "INSERT INTO promoted_commits(commit_sha, prefix_sha, promoted_at) VALUES (?1, ?1, ?2)",
        rusqlite::params![pinned, now.to_string()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO promoted_commits(commit_sha, prefix_sha, promoted_at) VALUES (?1, ?1, ?2)",
        rusqlite::params![promoted, now.plus_seconds(60.0).to_string()],
    )
    .unwrap();
    let machine = MachineId::new("m-1").unwrap();
    conn.execute(
        "INSERT INTO audit_runs(id, machine, assigned_at, commit_sha, lane, family, ticket)
         VALUES (7, ?1, ?2, ?3, 0, 'fuzz', 'AB123')",
        rusqlite::params![machine.as_str(), now.to_string(), pinned],
    )
    .unwrap();

    let writer = Writer {
        machine: machine.clone(),
        actor: "daemon-m-1".to_owned(),
    };
    let finding = ExplorationFind {
        check: CheckName::new("fuzz:42").unwrap(),
        machine,
        host: "jarvis".to_owned(),
        commit: Commit::new(pinned).unwrap(),
        replay: "ignite test fuzz:42".to_owned(),
        output: "assertion failed".to_owned(),
    };
    let done = AuditRequest::Finish(Completion {
        id: 7,
        cpu_s: 120.0,
        outcome: Some(Outcome::Fail),
        finds: vec![finding.clone(), finding],
        report: None,
        stopped: false,
    });
    let body = serde_json::to_vec(&done).unwrap();
    let reply = super::handle(&mut conn, &writer, None, &body, now.plus_seconds(120.0));
    assert_eq!(reply.status, 200);

    let filed_ids: Vec<String> = conn
        .prepare("SELECT id FROM tickets WHERE json_extract(metadata, '$.ignite_fault.category') = 'found'")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(filed_ids.len(), 1);
    let ticket = tickets::load(&conn, &filed_ids[0]).unwrap().unwrap();
    assert!(ticket.body.contains(pinned));
    assert!(ticket.body.contains("replay: ignite test fuzz:42"));
    assert!(ticket.body.contains("assertion failed"));
    assert!(tickets::comments(&conn, &filed_ids[0]).unwrap().is_empty());

    let discoveries: i64 = conn
        .query_row(
            "SELECT count(*) FROM audit_discoveries WHERE ticket = ?1 AND check_name = 'fuzz:42'",
            [&filed_ids[0]],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(discoveries, 1);
}
