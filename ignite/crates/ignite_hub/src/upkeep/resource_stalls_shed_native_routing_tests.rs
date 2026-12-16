//! Which systems a scheduled sweep's repair ticket may run on. On Dec 15, 15
//! repairs of an oracle sweep that ran on Linux were pinned to Linux, although
//! the oracle family declares `platforms = "any"`, so they queued behind one
//! machine while the Macs had no eligible ticket.

use super::*;
use ignite_store::hub::tip_coverage::native::{Repair, save_repairs};

/// The metadata key in which Ignite records the requirement it chose.
const AUTO_OS: &str = "ignite_regression_os";

/// Publishes the platforms of the `frames` family, as a reviewed manifest would.
fn declare(conn: &Connection, platforms: &serde_json::Value) {
    let routes = serde_json::json!({ "frames": { "platforms": platforms } });
    conn.execute(
        "INSERT INTO meta(key,value) VALUES('finding_routes',?1)
         ON CONFLICT(key) DO UPDATE SET value=excluded.value",
        [routes.to_string()],
    )
    .unwrap();
}

/// A failure of `frames:table` that a sweep on `platform` reported at `aaaa`,
/// whose result is keyed by `keyed`.
fn failed(conn: &mut Connection, platform: Os, keyed: Option<Os>, minute: u32) -> TicketId {
    let row = Repair {
        platform,
        target: "aaaa".parse().unwrap(),
        failure: Failure {
            key: ResultKey {
                check: "frames:table".parse().unwrap(),
                hash: "a".repeat(64).parse().unwrap(),
                platform: keyed,
            },
            output: "table exceeded budget".into(),
        },
        owner: None,
        fix: None,
        passed: None,
        open_for: None,
    };
    save_repairs(conn, &[row]).unwrap();
    upkeep(conn, minute);
    repairs(conn).unwrap()[0].owner.clone().unwrap()
}

fn upkeep(conn: &mut Connection, minute: u32) {
    record(conn, "m-1", minute..=minute, healthy());
    Upkeep::new(None).unwrap().pass(conn, at(minute)).unwrap();
}

fn set_os(conn: &mut Connection, id: &TicketId, os: Option<Os>, minute: u32) {
    crate::upkeep::tests::apply(
        conn,
        vec![Operation::Update {
            id: id.to_string(),
            set: Some(TicketFields {
                needs_os: Some(os),
                ..TicketFields::default()
            }),
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
            set_meta: std::collections::BTreeMap::default(),
            unset_meta: Vec::new(),
        }],
        at(minute),
    );
}

/// Makes a ticket look like one filed before Ignite recorded its own choice.
fn forget_choice(conn: &Connection, id: &TicketId) {
    conn.execute(
        "UPDATE tickets SET metadata=json_remove(metadata,'$.' || ?2) WHERE id=?1",
        params![id.as_str(), AUTO_OS],
    )
    .unwrap();
    assert!(!ticket(conn, id.as_str()).metadata.contains_key(AUTO_OS));
}

#[test]
fn a_portable_failure_on_linux_can_go_to_macos() {
    let mut conn = setup();
    declare(&conn, &serde_json::json!("any"));
    let id = failed(&mut conn, Os::Linux, None, 1);
    let repair = ticket(&conn, id.as_str());
    assert_eq!(repair.needs_os, None);
    assert_eq!(repair.title, "Repair frames:table on linux");
    assert!(
        repair.body.contains("on linux at master `aaaa`")
            && repair.body.contains("on any machine that runs `frames`"),
        "{}",
        repair.body
    );
    // The row keeps where it failed and its result key for the proof.
    let row = repairs(&conn).unwrap().pop().unwrap();
    assert_eq!(row.platform, Os::Linux);
    assert_eq!(row.failure.key.platform, None);
    assert_eq!(gate(&mut conn, id.as_str()), ["frames:table"]);
}

#[test]
fn a_matrix_failure_is_unpinned_but_only_a_pass_on_its_platform_clears_it() {
    let mut conn = setup();
    declare(&conn, &serde_json::json!(["macos", "linux"]));
    let id = failed(&mut conn, Os::Linux, Some(Os::Linux), 1);
    let repair = ticket(&conn, id.as_str());
    assert_eq!(repair.needs_os, None);
    assert!(
        repair
            .body
            .contains("Only a pass on linux proves it repaired"),
        "{}",
        repair.body
    );
    // A landing that proved the check on macOS does not repair the Linux failure.
    let mac = landed(&mut conn, "macos");
    upkeep(&mut conn, 2);
    let row = repairs(&conn).unwrap().pop().unwrap();
    assert!(row.fix.is_none());
    assert_eq!(row.owner.as_ref(), Some(&id));
    assert_ne!(row.owner.as_ref(), Some(&mac));
    assert_eq!(ticket(&conn, id.as_str()).status, Status::Open);
}

#[test]
fn a_check_declared_for_one_system_stays_pinned() {
    let mut conn = setup();
    declare(&conn, &serde_json::json!(["macos"]));
    let id = failed(&mut conn, Os::Macos, Some(Os::Macos), 1);
    let repair = ticket(&conn, id.as_str());
    assert_eq!(repair.needs_os, Some(Os::Macos));
    assert!(
        repair.body.contains("--rerun` on macos."),
        "{}",
        repair.body
    );
}

#[test]
fn an_undeclared_family_keeps_the_sweep_platform() {
    let mut conn = setup();
    let id = failed(&mut conn, Os::Linux, None, 1);
    assert_eq!(ticket(&conn, id.as_str()).needs_os, Some(Os::Linux));
}

#[test]
fn an_old_automatic_pin_follows_the_published_declaration() {
    let mut conn = setup();
    let id = failed(&mut conn, Os::Linux, None, 1);
    assert_eq!(ticket(&conn, id.as_str()).needs_os, Some(Os::Linux));
    forget_choice(&conn, &id);
    declare(&conn, &serde_json::json!("any"));
    upkeep(&mut conn, 2);
    let repair = ticket(&conn, id.as_str());
    assert_eq!(repair.needs_os, None);
    assert_eq!(repair.metadata[AUTO_OS], serde_json::Value::Null);
    // A declaration that later names one system pins it again.
    declare(&conn, &serde_json::json!(["macos"]));
    upkeep(&mut conn, 3);
    assert_eq!(ticket(&conn, id.as_str()).needs_os, Some(Os::Macos));
}

#[test]
fn a_requirement_set_by_hand_stays() {
    let mut conn = setup();
    // One set after Ignite recorded its choice.
    let id = failed(&mut conn, Os::Linux, None, 1);
    set_os(&mut conn, &id, Some(Os::Windows), 2);
    declare(&conn, &serde_json::json!("any"));
    upkeep(&mut conn, 3);
    assert_eq!(ticket(&conn, id.as_str()).needs_os, Some(Os::Windows));

    // One set on a ticket filed before Ignite recorded its choice.
    let mut conn = setup();
    let id = failed(&mut conn, Os::Linux, None, 1);
    forget_choice(&conn, &id);
    set_os(&mut conn, &id, Some(Os::Macos), 2);
    declare(&conn, &serde_json::json!("any"));
    upkeep(&mut conn, 3);
    assert_eq!(ticket(&conn, id.as_str()).needs_os, Some(Os::Macos));
}
