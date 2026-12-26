//! A ticket whose text names an `ignite` command that only a fleet machine can run, such as a
//! vizier round that reads `ignite ledger`, needs `fleet`, so the cloud is not offered it and a
//! fleet machine is. Before, the cloud took such tickets and released them with `--needs fleet`.

use super::*;

/// Sets the ticket's body, as a scheduled ticket's copy of its template's body is set.
fn set_body(conn: &Connection, id: &TicketId, body: &str) {
    conn.execute(
        "UPDATE tickets SET body = ?2 WHERE id = ?1",
        rusqlite::params![id.as_str(), body],
    )
    .unwrap();
}

#[test]
fn a_ticket_naming_a_hub_command_goes_to_a_fleet_machine_and_not_the_cloud() {
    let mut conn = hub_with_cloud();
    set_cloud(&mut conn, true, 2);
    let round = ticket(&mut conn, "vizier round", &[], "docs/vizier.md");
    set_body(
        &conn,
        &round,
        "Read `ignite ledger --hours 24` and the Fleet page, then rebalance.",
    );

    let reply = ask(&mut conn, "m-1", true, start());
    assert!(reply.get("ticket").is_none(), "{reply}");
    assert!(refusal(&reply).contains("such as fleet"), "{reply}");
    let needs = super::super::ticket_needs(&conn, &round).unwrap();
    assert_eq!(
        needs[0].source,
        ignite_core::needs::NeedSource::Command {
            command: "ignite ledger".to_owned()
        }
    );

    // A ticket that names only commands a cloud session may run still reaches the cloud.
    let audit = ticket(&mut conn, "audit", &[], "docs/audit.md");
    set_body(
        &conn,
        &audit,
        "Read `ignite ticket show TX1`, and finish with `ignite close -m <why>`.",
    );
    let reply = ask(&mut conn, "m-1", true, at(1.0));
    assert_eq!(reply["ticket"], audit.as_str(), "{reply}");

    // A fleet machine is offered the round.
    let reply = ask(&mut conn, "m-2", false, at(2.0));
    assert_eq!(reply["ticket"], round.as_str(), "{reply}");
}

#[test]
fn a_historical_setup_path_does_not_pin_a_prompt_only_ticket_to_the_fleet() {
    let mut conn = hub_with_cloud();
    set_cloud(&mut conn, true, 2);
    let mut routing = Routing::load(&conn).unwrap();
    routing.capabilities.paths =
        BTreeMap::from([("tools/cloud/**".to_owned(), "fleet".to_owned())]);
    routing.publish(&conn).unwrap();

    let prompt_only = ticket(&mut conn, "verify codex prompt", &[], "");
    set_body(
        &conn,
        &prompt_only,
        "Update `ignite/crates/ignite_core/src/cli/cloud.rs` and its unit tests.\n\
         Historical files: tools/cloud/setup_codex.sh (updated in an earlier fix).",
    );
    let setup_edit = ticket(&mut conn, "update codex setup", &[], "");
    set_body(
        &conn,
        &setup_edit,
        "Update the Codex setup script.\n\
         Files: tools/cloud/setup_codex.sh",
    );

    assert!(
        super::super::ticket_needs(&conn, &prompt_only)
            .unwrap()
            .is_empty()
    );
    let needs = super::super::ticket_needs(&conn, &setup_edit).unwrap();
    assert_eq!(needs.len(), 1, "{needs:?}");
    assert_eq!(needs[0].capability.as_str(), "fleet");
    assert_eq!(
        needs[0].source,
        ignite_core::needs::NeedSource::Path {
            pattern: "tools/cloud/**".to_owned(),
            file: "tools/cloud/setup_codex.sh".to_owned(),
        }
    );

    let reply = ask(&mut conn, "m-1", true, start());
    assert_eq!(reply["ticket"], prompt_only.as_str(), "{reply}");

    let reply = ask(&mut conn, "m-1", true, at(1.0));
    assert!(reply.get("ticket").is_none(), "{reply}");
    assert!(refusal(&reply).contains("such as fleet"), "{reply}");

    let reply = ask(&mut conn, "m-2", false, at(2.0));
    assert_eq!(reply["ticket"], setup_edit.as_str(), "{reply}");
}
