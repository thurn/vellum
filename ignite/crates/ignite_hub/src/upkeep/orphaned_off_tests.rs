//! Every switched-off check gets one owner: a per-family triage ticket, whoever switched it off.

use ignite_core::fakes::FakeClock;
use ignite_core::protocol::hub::CheckState;
use ignite_core::protocol::tickets::{Operation, TicketFields, TicketType};
use ignite_core::traits::Clock;
use ignite_store::hub::{self, tickets, tips};
use rusqlite::{Connection, params};

use super::super::tests::{apply, create, list_check, start};
use super::super::triage::{LIMIT, TITLE_PREFIX};
use super::{alert_unowned, restore, unowned};

/// Lists `check` switched off by `actor`, as `check_state::switch` records it.
fn off(conn: &mut Connection, check: &str, actor: &str, clock: &FakeClock) {
    list_check(conn, check);
    hub::checks::set_state(conn, check, CheckState::Off).unwrap();
    conn.execute(
        "INSERT INTO check_state_changes (check_name, state, previous, actor, machine, note, at)
         VALUES (?1, 'off', 'on', ?2, 'm-1', 'why it went off', ?3)",
        params![check, actor, clock.now().to_string()],
    )
    .unwrap();
}

fn listing(conn: &Connection, family: &str, hash: &str, checks: &[&str], clock: &FakeClock) {
    let items: Vec<_> = checks
        .iter()
        .map(|check| serde_json::json!({ "check": check }))
        .collect();
    hub::listings::put(
        conn,
        family,
        hash,
        &serde_json::json!({ "checks": items }).to_string(),
        "m-1",
        &clock.now().to_string(),
    )
    .unwrap();
}

fn verified(conn: &Connection, commit: &str, clock: &FakeClock) {
    conn.execute(
        "INSERT INTO tips (commit_sha, seen, verified, state) VALUES (?1, ?2, ?2, 'verified')",
        params![commit, clock.now().to_string()],
    )
    .unwrap();
}

fn holder(conn: &Connection, check: &str) -> Option<String> {
    tips::open_regressions(conn)
        .unwrap()
        .into_iter()
        .find(|(name, _)| name == check)
        .map(|(_, ticket)| ticket)
}

fn comments(conn: &Connection, ticket: &str) -> String {
    let mut select = conn
        .prepare("SELECT text FROM comments WHERE ticket = ?1 ORDER BY n")
        .unwrap();
    select
        .query_map([ticket], |row| row.get::<_, String>(0))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap()
        .join("\n")
}

/// On 2026-12-17, 530 switched-off checks had no owner. Upkeep had skipped the ones a person
/// switched off, the ones no listing named any more, and every check while the landings freeze
/// was in force.
#[test]
fn every_switch_off_whoever_made_it_joins_its_familys_triage_ticket() {
    let mut conn = hub::open_in_memory().unwrap();
    let clock = start();
    off(&mut conn, "pkg:by-upkeep", "ignite-upkeep", &clock);
    off(&mut conn, "pkg:by-train", "train", &clock);
    off(&mut conn, "pkg:by-hand", "local_abc", &clock);
    off(&mut conn, "pkg:renamed", "candidate", &clock);
    off(&mut conn, "other:one", "ignite-upkeep", &clock);
    // A retired check waits for its tip, not for an owner.
    off(&mut conn, "pkg:retired", "ignite-upkeep", &clock);
    let old = apply(
        &mut conn,
        vec![create("old", TicketType::Bug, None, &[])],
        clock.now(),
    )
    .remove(0);
    conn.execute(
        "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
         VALUES ('pkg:retired', ?1, 'b', 'a', 'retired')",
        [&old],
    )
    .unwrap();
    verified(&conn, "aaaa", &clock);
    let listed = [
        "pkg:by-upkeep",
        "pkg:by-train",
        "pkg:by-hand",
        "pkg:retired",
    ];
    listing(&conn, "pkg", "h1", &listed, &clock);
    hub::emergency::impose(
        &conn,
        &ignite_core::protocol::emergency::Emergency {
            ticket: "T1111".parse().unwrap(),
            session: "local_a".parse().unwrap(),
            machine: "m-1".parse().unwrap(),
            declared_at: clock.now(),
            renewed_at: clock.now(),
            scope: ignite_core::protocol::emergency::EmergencyScope::Landings,
            allowed: Vec::new(),
            until_master_holds: None,
        },
    )
    .unwrap();

    let filed = restore(&mut conn, clock.now()).unwrap();

    assert_eq!(filed.len(), 2, "{filed:?}");
    let pkg = holder(&conn, "pkg:by-upkeep").unwrap();
    for check in ["pkg:by-train", "pkg:by-hand", "pkg:renamed"] {
        assert_eq!(
            holder(&conn, check).as_deref(),
            Some(pkg.as_str()),
            "{check}"
        );
    }
    assert_ne!(holder(&conn, "other:one").unwrap(), pkg);
    assert_eq!(holder(&conn, "pkg:retired"), None);
    let ticket = tickets::load(&conn, &pkg).unwrap().unwrap();
    assert_eq!(ticket.title, format!("{TITLE_PREFIX}pkg checks"));
    for label in ["check:pkg", "tier:light", "hub"] {
        assert!(ticket.labels.iter().any(|l| l == label), "{label}");
    }
    let said = comments(&conn, &pkg);
    assert!(
        said.contains("`pkg:by-hand`: switched off by local_abc on 2026-11-17: why it went off"),
        "{said}"
    );
    assert!(
        said.contains(
            "`pkg:renamed`: switched off by candidate on 2026-11-17: why it went off \
                       No stored listing of its family names it any more: retire it."
        ),
        "{said}"
    );
    assert!(!said.contains(
        "`pkg:by-upkeep`: switched off by ignite-upkeep on 2026-11-17: why it went off No stored"
    ));
    assert!(unowned(&conn).unwrap().is_empty());
    assert!(restore(&mut conn, clock.now()).unwrap().is_empty());
}

/// The cause of most of the 443 ownerless automatic switch-offs: upkeep owned a check only when
/// every listing stored since the latest verified tip named it. A renamed test is named by none,
/// and a check of a family whose trees store a smaller listing beside the full one is named by
/// only some. Both now get an owner, and only the renamed one is marked to retire.
#[test]
fn a_check_named_by_only_some_listings_or_by_none_still_gets_an_owner() {
    let mut conn = hub::open_in_memory().unwrap();
    let clock = start();
    off(&mut conn, "pkg:full-only", "candidate", &clock);
    off(&mut conn, "pkg:old_name", "ignite-upkeep", &clock);
    verified(&conn, "aaaa", &clock);
    clock.advance(60.0);
    listing(
        &conn,
        "pkg",
        "full",
        &["pkg:full-only", "pkg:new_name"],
        &clock,
    );
    clock.advance(60.0);
    listing(&conn, "pkg", "small", &["pkg:new_name"], &clock);

    let [ticket]: [String; 1] = restore(&mut conn, clock.now()).unwrap().try_into().unwrap();

    assert_eq!(
        holder(&conn, "pkg:full-only").as_deref(),
        Some(ticket.as_str())
    );
    assert_eq!(
        holder(&conn, "pkg:old_name").as_deref(),
        Some(ticket.as_str())
    );
    let said = comments(&conn, &ticket);
    assert!(said.contains("`pkg:old_name`: switched off by ignite-upkeep on 2026-11-17: why it went off No stored listing"), "{said}");
    assert!(!said.contains("`pkg:full-only`: switched off by candidate on 2026-11-17: why it went off No stored listing"), "{said}");
}

/// A triage ticket filed by hand is adopted, and a ticket holds at most [`LIMIT`] checks.
#[test]
fn a_hand_filed_triage_ticket_is_adopted_and_a_full_one_opens_another() {
    let mut conn = hub::open_in_memory().unwrap();
    let clock = start();
    let adopted = apply(
        &mut conn,
        vec![Operation::Create {
            fields: TicketFields {
                title: Some(format!("{TITLE_PREFIX}pkg and other checks")),
                labels: Some(vec!["check:pkg".to_owned(), "check:other".to_owned()]),
                ticket_type: Some(TicketType::Chore),
                ..TicketFields::default()
            },
            parent: None,
            deps: Vec::new(),
            request_key: None,
        }],
        clock.now(),
    )
    .remove(0);
    let names: Vec<String> = (0..LIMIT + 5).map(|i| format!("pkg:c{i:03}")).collect();
    for name in &names {
        off(&mut conn, name, "ignite-upkeep", &clock);
    }

    let [second]: [String; 1] = restore(&mut conn, clock.now()).unwrap().try_into().unwrap();

    let held_by = |ticket: &str| {
        tips::open_regressions(&conn)
            .unwrap()
            .into_iter()
            .filter(|(_, holder)| holder == ticket)
            .count()
    };
    assert_eq!(held_by(&adopted), LIMIT);
    assert_eq!(held_by(&second), 5);
    assert_eq!(holder(&conn, &names[0]).as_deref(), Some(adopted.as_str()));
    assert_eq!(
        holder(&conn, &names[LIMIT]).as_deref(),
        Some(second.as_str())
    );
}

/// A check left without an owner for an hour files an alert, which names it.
#[test]
fn a_check_unowned_for_an_hour_files_an_alert() {
    let mut conn = hub::open_in_memory().unwrap();
    let clock = start();
    off(&mut conn, "pkg:lost", "local_abc", &clock);

    assert!(alert_unowned(&mut conn, clock.now()).unwrap().is_empty());
    clock.advance(1800.0);
    assert!(alert_unowned(&mut conn, clock.now()).unwrap().is_empty());
    clock.advance(1800.0);
    let [alert] = alert_unowned(&mut conn, clock.now())
        .unwrap()
        .try_into()
        .unwrap();
    let ticket = tickets::load(&conn, &alert.ticket).unwrap().unwrap();
    assert!(ticket.body.contains("- `pkg:lost`"), "{}", ticket.body);

    // Once owned, the clock starts again.
    restore(&mut conn, clock.now()).unwrap();
    assert!(alert_unowned(&mut conn, clock.now()).unwrap().is_empty());
    off(&mut conn, "pkg:another", "local_abc", &clock);
    clock.advance(1800.0);
    assert!(alert_unowned(&mut conn, clock.now()).unwrap().is_empty());
}
