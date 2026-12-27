//! `POST /landed` switching on the landing ticket's own switched-off regression checks that its
//! gate ran and passed.

use ignite_core::config::Os;
use ignite_core::manifest::Manifest;
use ignite_core::protocol::hub::CheckState;
use ignite_core::protocol::tickets::Status;
use ignite_store::hub::{check_state, checks, rows, tickets};
use rusqlite::Connection;
use serde_json::json;

use crate::upkeep::orphaned_off::restore;

use super::closing::SWITCHED_ON;
use super::tests::{at, claim, file, landed, open, post, register, start};

/// Workers once switched such a check on before landing its fix, and every tip round without
/// the fix then failed it again. The landing now asks the hub to switch it on.
#[test]
fn a_landing_switches_on_its_own_off_checks_and_leaves_other_off_checks_alone() {
    let mut conn = open();
    let ids = file(&mut conn, &[("fix a", &[], &[]), ("fix b", &[], &[])]);
    let (mine, other) = (ids[0].as_str(), ids[1].as_str());
    let names = ["unit:a", "unit:b", "unit:c"];
    let rows: Vec<rows::Check> = names
        .iter()
        .map(|name| rows::Check {
            name: (*name).to_owned(),
            family: "unit".to_owned(),
            kind: "regression".to_owned(),
            state: "off".to_owned(),
            check_group: "group".to_owned(),
        })
        .collect();
    checks::upsert(&mut conn, &rows).unwrap();
    // `unit:a` and `unit:c` are `mine`'s regressions, `unit:b` is `other`'s.
    for (check, ticket) in [("unit:a", mine), ("unit:b", other), ("unit:c", mine)] {
        conn.execute(
            "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
             VALUES (?1, ?2, 'b1', 'a1', 'open')",
            [check, ticket],
        )
        .unwrap();
    }
    assert_eq!(
        post(&mut conn, "/claims", &claim(mine, "local_a"), start()).0,
        200
    );
    // The gate passed `unit:a`; `unit:b` is named too, but another ticket holds it.
    let mut body = landed(mine, "local_a", "fixed a");
    body["switch_on"] = serde_json::json!(["unit:a", "unit:b"]);
    body["work"]["repair_passes"] =
        json!([{"check": "unit:a", "hash": "1".repeat(64), "platform": null}]);

    let (status, reply) = post(&mut conn, "/landed", &body, at(1.0));

    assert_eq!(status, 200, "{reply}");
    let state = |check: &str| check_state::state(&conn, check).unwrap();
    assert_eq!(state("unit:a"), Some(CheckState::On));
    assert_eq!(
        state("unit:b"),
        Some(CheckState::Off),
        "another ticket's check"
    );
    assert_eq!(
        state("unit:c"),
        Some(CheckState::Off),
        "the gate did not pass it"
    );
    let (actor, machine, note, ticket): (String, String, String, String) = conn
        .query_row(
            "SELECT actor, machine, note, ticket FROM check_state_changes
             WHERE check_name = 'unit:a' AND state = 'on'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();
    assert_eq!(
        (
            actor.as_str(),
            machine.as_str(),
            note.as_str(),
            ticket.as_str()
        ),
        ("local_a", "m-1", SWITCHED_ON, mine)
    );
}

#[test]
fn a_landing_retires_its_own_deleted_check_separately_from_passing() {
    let mut conn = open();
    let ids = file(&mut conn, &[("delete test", &[], &[]), ("other", &[], &[])]);
    let (mine, other) = (ids[0].as_str(), ids[1].as_str());
    let rows: Vec<rows::Check> = ["unit:deleted", "unit:other"]
        .iter()
        .map(|name| rows::Check {
            name: (*name).to_owned(),
            family: "unit".to_owned(),
            kind: "regression".to_owned(),
            state: "off".to_owned(),
            check_group: "group".to_owned(),
        })
        .collect();
    checks::upsert(&mut conn, &rows).unwrap();
    for (check, ticket) in [("unit:deleted", mine), ("unit:other", other)] {
        conn.execute(
            "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
             VALUES (?1, ?2, 'b1', 'a1', 'open')",
            [check, ticket],
        )
        .unwrap();
    }
    // Seed a historical failure result that must be preserved.
    conn.execute(
        "INSERT INTO results (check_name, hash, platform, outcome, machine, record, at, last_lookup)
         VALUES ('unit:deleted', 'h1', '', 'fail', 'm-1', 1, '2026-11-01T00:00:00.000Z', '2026-11-01T00:00:00.000Z')",
        [],
    )
    .unwrap();
    assert_eq!(
        post(&mut conn, "/claims", &claim(mine, "local_a"), start()).0,
        200
    );
    let mut body = landed(mine, "local_a", "remove obsolete test");
    body["retire"] = serde_json::json!(["unit:deleted", "unit:other"]);

    let (status, reply) = post(&mut conn, "/landed", &body, at(1.0));

    assert_eq!(status, 200, "{reply}");
    let reg_state = |check: &str| -> String {
        conn.query_row(
            "SELECT state FROM regressions WHERE check_name = ?1",
            [check],
            |row| row.get(0),
        )
        .unwrap()
    };
    assert_eq!(reg_state("unit:deleted"), ignite_store::hub::tips::RETIRED);
    assert_eq!(reg_state("unit:other"), ignite_store::hub::tips::OPEN);
    // A gate's listing cannot settle a deletion, so the check stays off until a verified tip
    // that contains the landing confirms it (see `retired_checks_are_settled_by_the_next_tip`).
    assert_eq!(
        check_state::state(&conn, "unit:deleted").unwrap(),
        Some(CheckState::Off)
    );
    assert_eq!(
        check_state::state(&conn, "unit:other").unwrap(),
        Some(CheckState::Off)
    );
    let (actor, evidence, note): (String, String, String) = conn
        .query_row(
            "SELECT actor, evidence, note FROM check_retirements WHERE check_name = 'unit:deleted'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(
        (actor.as_str(), evidence.as_str(), note.as_str()),
        ("local_a", "candidate-listing", "remove obsolete test")
    );
    let count = |sql: &str| -> i64 { conn.query_row(sql, [], |row| row.get(0)).unwrap() };
    assert_eq!(
        count("SELECT count(*) FROM results WHERE check_name = 'unit:deleted'"),
        1
    );
    assert_eq!(
        count(
            "SELECT count(*) FROM results WHERE check_name = 'unit:deleted' AND outcome = 'pass'"
        ),
        0
    );
    assert_eq!(
        count("SELECT count(*) FROM check_fix_outcomes WHERE check_name = 'unit:deleted'"),
        0
    );
    assert!(
        ignite_store::hub::tips::open_regressions(&conn)
            .unwrap()
            .into_iter()
            .all(|(check, _)| check != "unit:deleted")
    );
}

/// A regression ticket once held checks of eight landings, and its fix for the first could land
/// only after every other check passed. A landing whose gate found some of the ticket's checks
/// failing at its base as well now lands; the hub switches on what it fixed and releases the
/// ticket, with a comment naming the checks still failing, instead of closing it.
#[test]
fn a_landing_with_checks_still_failing_releases_its_ticket_instead_of_closing_it() {
    let mut conn = open();
    let ids = file(&mut conn, &[("fix a", &[], &[])]);
    let mine = ids[0].as_str();
    let rows: Vec<rows::Check> = ["unit:a", "unit:d"]
        .iter()
        .map(|name| rows::Check {
            name: (*name).to_owned(),
            family: "unit".to_owned(),
            kind: "regression".to_owned(),
            state: "off".to_owned(),
            check_group: "group".to_owned(),
        })
        .collect();
    checks::upsert(&mut conn, &rows).unwrap();
    for check in ["unit:a", "unit:d"] {
        conn.execute(
            "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
             VALUES (?1, ?2, 'b1', 'a1', 'open')",
            [check, mine],
        )
        .unwrap();
    }
    assert_eq!(
        post(&mut conn, "/claims", &claim(mine, "local_a"), start()).0,
        200
    );
    let mut body = landed(mine, "local_a", "fixed a");
    body["switch_on"] = serde_json::json!(["unit:a"]);
    body["work"]["repair_passes"] =
        json!([{"check": "unit:a", "hash": "1".repeat(64), "platform": null}]);
    body["still_failing"] = serde_json::json!(["unit:d"]);

    let (status, reply) = post(&mut conn, "/landed", &body, at(1.0));

    assert_eq!(status, 200, "{reply}");
    let ticket = ignite_store::hub::tickets::load(&conn, mine)
        .unwrap()
        .unwrap();
    assert_eq!(ticket.status, Status::Open);
    assert_eq!(ticket.assignee, None);
    assert!(ticket.landed.is_some());
    let comments = ignite_store::hub::tickets::comments(&conn, mine).unwrap();
    let last = &comments.last().unwrap().text;
    assert!(last.contains("still fail"), "{last}");
    assert!(last.contains("unit:d"), "{last}");
    let state = |check: &str| check_state::state(&conn, check).unwrap();
    assert_eq!(state("unit:a"), Some(CheckState::On));
    assert_eq!(state("unit:d"), Some(CheckState::Off));
    assert!(
        ignite_store::hub::tips::open_regressions(&conn)
            .unwrap()
            .contains(&("unit:d".to_owned(), mine.to_owned()))
    );
    // A repeat of the landing answers as the first did and leaves the ticket open.
    let (status, reply) = post(&mut conn, "/landed", &body, at(2.0));
    assert_eq!(status, 200, "{reply}");
    let ticket = ignite_store::hub::tickets::load(&conn, mine)
        .unwrap()
        .unwrap();
    assert_eq!(ticket.status, Status::Open);
}

/// On 2026-12-10 a hanging check was added to a regression ticket and switched off about a
/// minute before that ticket's landing for another check pushed. The landing's gate never ran
/// the new check, the ticket closed, and the check stayed off with no open ticket owning it, so
/// no tip could fail it and reopen the ticket. Such a landing now releases its ticket instead.
#[test]
fn a_landing_whose_gate_did_not_run_an_off_check_on_its_ticket_releases_the_ticket() {
    let mut conn = open();
    let ids = file(&mut conn, &[("fix a", &[], &[])]);
    let mine = ids[0].as_str();
    let rows: Vec<rows::Check> = ["unit:a", "unit:added"]
        .iter()
        .map(|name| rows::Check {
            name: (*name).to_owned(),
            family: "unit".to_owned(),
            kind: "regression".to_owned(),
            state: "off".to_owned(),
            check_group: "group".to_owned(),
        })
        .collect();
    checks::upsert(&mut conn, &rows).unwrap();
    for check in ["unit:a", "unit:added"] {
        conn.execute(
            "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
             VALUES (?1, ?2, 'b1', 'a1', 'open')",
            [check, mine],
        )
        .unwrap();
    }
    assert_eq!(
        post(&mut conn, "/claims", &claim(mine, "local_a"), start()).0,
        200
    );
    // The gate ran and passed `unit:a`; `unit:added` joined the ticket after the gate began.
    let mut body = landed(mine, "local_a", "fixed a");
    body["switch_on"] = serde_json::json!(["unit:a"]);
    body["work"]["repair_passes"] =
        json!([{"check": "unit:a", "hash": "1".repeat(64), "platform": null}]);

    let (status, reply) = post(&mut conn, "/landed", &body, at(1.0));

    assert_eq!(status, 200, "{reply}");
    let ticket = ignite_store::hub::tickets::load(&conn, mine)
        .unwrap()
        .unwrap();
    assert_eq!(ticket.status, Status::Open);
    assert_eq!(ticket.assignee, None);
    let comments = ignite_store::hub::tickets::comments(&conn, mine).unwrap();
    let last = &comments.last().unwrap().text;
    assert!(last.contains("did not run"), "{last}");
    assert!(last.contains("unit:added"), "{last}");
    assert!(!last.contains("unit:a,"), "{last}");
    let state = |check: &str| check_state::state(&conn, check).unwrap();
    assert_eq!(state("unit:a"), Some(CheckState::On));
    assert_eq!(state("unit:added"), Some(CheckState::Off));
}

/// Posts `/tips/verified` for `commit`, first seen at `seen`, whose listing left out `absent`
/// and still names `listed`.
fn verify_tip(
    conn: &mut rusqlite::Connection,
    commit: &str,
    seen: f64,
    absent: &[&str],
    listed: &[&str],
) {
    use ignite_core::protocol::hub::{TipState, TipVerified};
    ignite_store::hub::tips::seen(conn, commit, at(seen)).unwrap();
    let names = |list: &[&str]| Some(list.iter().map(|c| c.parse().unwrap()).collect());
    let tip = TipVerified {
        commit: commit.parse().unwrap(),
        machine: "m-1".parse().unwrap(),
        state: TipState::Verified,
        regression_passes: Some(Vec::new()),
        regression_absences: names(absent),
        regression_listed: names(listed),
        failure: None,
        failed_descendant: None,
    };
    let request = super::Request {
        method: "POST".into(),
        path: "/tips/verified".into(),
        query: Vec::new(),
        writer: Some(crate::auth::Writer {
            machine: tip.machine.clone(),
            actor: "verifier".into(),
        }),
        body: serde_json::to_vec(&tip).unwrap(),
        headers: Vec::new(),
    };
    let response = crate::routes::checks::handle(conn, &request, at(seen + 1.0)).unwrap();
    assert_eq!(response.status, 200);
}

/// On 2026-12-12 a landing retired 21 interface checks that its gate's listing left out but
/// tip verification's listing of the same commits still named. The hub switched them on, and
/// two later tips failed on them. Now they stay off, and the first verified tip that contains
/// the landing settles each one: switched on when its listing leaves the check out, and
/// reopened on its ticket when the listing still names it.
#[test]
fn retired_checks_are_settled_by_the_next_tip() {
    let mut conn = open();
    let ids = file(&mut conn, &[("delete tests", &[], &[])]);
    let mine = ids[0].as_str();
    let names = ["unit:gone", "unit:still-there", "other:unreported"];
    let rows: Vec<rows::Check> = names
        .iter()
        .map(|name| rows::Check {
            name: (*name).to_owned(),
            family: name.split(':').next().unwrap().to_owned(),
            kind: "regression".to_owned(),
            state: "off".to_owned(),
            check_group: "group".to_owned(),
        })
        .collect();
    checks::upsert(&mut conn, &rows).unwrap();
    for check in names {
        conn.execute(
            "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
             VALUES (?1, ?2, 'bbbb', 'aaaa', 'open')",
            [check, mine],
        )
        .unwrap();
    }
    // A tip the hub saw before the landing does not contain it.
    ignite_store::hub::tips::seen(&conn, "e0e0", at(0.5)).unwrap();
    assert_eq!(
        post(&mut conn, "/claims", &claim(mine, "local_a"), start()).0,
        200
    );
    let mut body = landed(mine, "local_a", "delete obsolete tests");
    body["retire"] = serde_json::json!(names);
    assert_eq!(post(&mut conn, "/landed", &body, at(1.0)).0, 200);
    let state = |conn: &rusqlite::Connection, check: &str| check_state::state(conn, check).unwrap();
    let reg_state = |conn: &rusqlite::Connection, check: &str| -> String {
        conn.query_row(
            "SELECT state FROM regressions WHERE check_name = ?1",
            [check],
            |row| row.get(0),
        )
        .unwrap()
    };
    let ticket_status = |conn: &rusqlite::Connection| -> String {
        conn.query_row("SELECT status FROM tickets WHERE id = ?1", [mine], |row| {
            row.get(0)
        })
        .unwrap()
    };
    assert_eq!(ticket_status(&conn), "closed");
    let unconfirmed = ignite_store::hub::retirements::unconfirmed(&conn).unwrap();
    assert_eq!(unconfirmed.len(), 3, "{unconfirmed:?}");

    // The earlier tip's verdict arrives late; it says nothing of the landing's checks.
    verify_tip(
        &mut conn,
        "e0e0",
        0.5,
        &["unit:gone"],
        &["unit:still-there"],
    );
    assert_eq!(state(&conn, "unit:gone"), Some(CheckState::Off));
    assert_eq!(reg_state(&conn, "unit:still-there"), "retired");

    verify_tip(
        &mut conn,
        "f1f1",
        10.0,
        &["unit:gone"],
        &["unit:still-there"],
    );

    assert_eq!(state(&conn, "unit:gone"), Some(CheckState::On));
    assert_eq!(reg_state(&conn, "unit:gone"), "retired");
    assert_eq!(state(&conn, "unit:still-there"), Some(CheckState::Off));
    assert_eq!(reg_state(&conn, "unit:still-there"), "reopened");
    assert_eq!(ticket_status(&conn), "open");
    let reopened: String = conn
        .query_row(
            "SELECT group_concat(text, char(10)) FROM comments WHERE ticket = ?1",
            [mine],
            |row| row.get(0),
        )
        .unwrap();
    assert!(reopened.contains("still lists it"), "{reopened}");
    // A family the tip did not list authoritatively waits for a later tip.
    assert_eq!(state(&conn, "other:unreported"), Some(CheckState::Off));
    let left: Vec<String> = ignite_store::hub::retirements::unconfirmed(&conn)
        .unwrap()
        .into_iter()
        .map(|pending| pending.check)
        .collect();
    assert_eq!(left, ["other:unreported"]);
}

/// A verified tip and a disabled check still listed by the Mac.
pub(super) fn list_disabled(conn: &mut Connection, family: &str) {
    let name = format!("{family}:orphan");
    checks::upsert(
        conn,
        &[rows::Check {
            name: name.clone(),
            family: family.to_owned(),
            kind: "regression".to_owned(),
            state: "off".to_owned(),
            check_group: "group".to_owned(),
        }],
    )
    .unwrap();
    verify_tip(conn, "cccc", 1.0, &[], &[]);
    ignite_store::hub::listings::put(
        conn,
        family,
        "h1",
        &json!({"checks":[{"check":name}]}).to_string(),
        "m-1",
        &at(2.0).to_string(),
    )
    .unwrap();
}

fn disabled_pkg(platforms: &str) -> Connection {
    let mut conn = open();
    register(&mut conn);
    let declaration = format!(
        r#"
[family.pkg]
kind = "regression"
adapter = "jsonl"
platforms = {platforms}
list = "list"
run = "run"
inputs = ["pkg/**"]
"#
    );
    let manifest = Manifest::from_files(&[("pkg.toml".into(), declaration)]).unwrap();
    super::publish_check_families(&conn, &manifest).unwrap();
    list_disabled(&mut conn, "pkg");
    conn
}

fn previous_regression(conn: &mut Connection, platform: Option<&str>) {
    let old = file(conn, &[("old fix", &[], &[])])[0].clone();
    conn.execute(
        "UPDATE tickets SET status = 'closed', closed_at = ?2 WHERE id = ?1",
        rusqlite::params![old.as_str(), at(0.5).to_string()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state, platform)
         VALUES ('pkg:orphan', ?1, 'bbbb', 'aaaa', 'fixed', ?2)",
        rusqlite::params![old.as_str(), platform],
    )
    .unwrap();
}

/// Restores `pkg:orphan` onto its family's triage ticket and checks that the ticket asks for
/// `needs_os` and that the regression keeps the platform `platform`.
fn restored_owner(conn: &mut Connection, needs_os: Option<Os>, platform: &str) -> String {
    let [owner]: [String; 1] = restore(conn, at(3.0)).unwrap().try_into().unwrap();
    assert_eq!(
        tickets::load(conn, &owner).unwrap().unwrap().needs_os,
        needs_os
    );
    let recorded: String = conn
        .query_row(
            "SELECT platform FROM regressions WHERE ticket = ?1 AND check_name = 'pkg:orphan'",
            [&owner],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(recorded, platform);
    assert!(restore(conn, at(3.5)).unwrap().is_empty());
    owner
}

/// A triage ticket holds every platform's checks of its family, so it asks for an operating
/// system only when the family runs on one. The regression keeps the platform of its recorded
/// failure, and a family's only platform being offline no longer leaves its check unowned.
#[test]
fn restored_orphan_keeps_a_recorded_failure_or_a_required_host() {
    let mut conn = disabled_pkg(r#""any""#);
    previous_regression(&mut conn, Some("linux"));
    restored_owner(&mut conn, None, "linux");

    let mut conn = disabled_pkg(r#"["linux"]"#);
    let linux = json!({"machine": "m-linux", "name": "linux", "os": "linux",
                       "cores": 18, "memory_mb": 65536, "families": ["pkg"], "version": "v"});
    let offline = at(-ignite_store::hub::fleet_settings::ONLINE_SECONDS);
    assert_eq!(
        post(&mut conn, "/machines/register", &linux, offline).0,
        200
    );
    restored_owner(&mut conn, Some(Os::Linux), "");
}

#[test]
fn restored_orphaned_check_stays_open_until_gate_switches_it_on() {
    let mut conn = disabled_pkg(r#""any""#);
    previous_regression(&mut conn, Some("linux"));
    let restored = restored_owner(&mut conn, None, "linux");
    let owner = restored.as_str();
    assert_eq!(
        post(&mut conn, "/claims", &claim(owner, "local_a"), at(4.0)).0,
        200
    );

    // Landing without running the off check releases the ticket instead of closing it.
    let mut body = landed(owner, "local_a", "unrelated");
    // A name alone from an older daemon does not prove a pass on this commit.
    body["switch_on"] = json!(["pkg:orphan"]);
    assert_eq!(post(&mut conn, "/landed", &body, at(5.0)).0, 200);
    assert_eq!(
        ignite_store::hub::tickets::load(&conn, owner)
            .unwrap()
            .unwrap()
            .status,
        Status::Open
    );
    assert_eq!(
        check_state::state(&conn, "pkg:orphan").unwrap(),
        Some(CheckState::Off)
    );

    // A replay can carry the old gate's key while the check's inputs have changed.
    assert_eq!(
        post(&mut conn, "/claims", &claim(owner, "local_retry"), at(5.1)).0,
        200
    );
    let mut replay = landed(owner, "local_retry", "replayed");
    replay["work"]["commits"] = json!(["dddd0000"]);
    replay["work"]["gated_base"] = json!("cccc");
    replay["work"]["repair_passes"] =
        json!([{"check": "pkg:orphan", "hash": "1".repeat(64), "platform": null}]);
    replay["switch_on"] = json!(["pkg:orphan"]);
    assert_eq!(post(&mut conn, "/landed", &replay, at(5.2)).0, 200);
    assert_eq!(
        check_state::state(&conn, "pkg:orphan").unwrap(),
        Some(CheckState::Off)
    );
    assert!(restore(&mut conn, at(5.3)).unwrap().is_empty());

    // Reclaiming and landing with a gate on the pushed inputs restores the check.
    assert_eq!(
        post(&mut conn, "/claims", &claim(owner, "local_b"), at(6.0)).0,
        200
    );
    let mut fixed = landed(owner, "local_b", "fixed pkg:orphan");
    fixed["work"]["commits"] = serde_json::json!(["dddd1111"]);
    fixed["switch_on"] = serde_json::json!(["pkg:orphan"]);
    fixed["work"]["repair_passes"] =
        json!([{"check": "pkg:orphan", "hash": "1".repeat(64), "platform": null}]);
    assert_eq!(post(&mut conn, "/landed", &fixed, at(7.0)).0, 200);
    assert_eq!(
        ignite_store::hub::tickets::load(&conn, owner)
            .unwrap()
            .unwrap()
            .status,
        Status::Closed
    );
    assert_eq!(
        check_state::state(&conn, "pkg:orphan").unwrap(),
        Some(CheckState::On)
    );
}

/// A landing by verdict gates the change on the ticket's base, and proves the held check on the
/// commit it pushes. Only that second pass switches the check on.
#[test]
fn a_pass_on_the_replayed_commit_switches_on_a_check_and_closes_its_ticket() {
    let mut conn = disabled_pkg(r#""any""#);
    previous_regression(&mut conn, None);
    let owner = restored_owner(&mut conn, None, "");
    let owner = owner.as_str();
    assert_eq!(
        post(&mut conn, "/claims", &claim(owner, "local_a"), at(4.0)).0,
        200
    );
    let key =
        |hash: &str| json!([{"check": "pkg:orphan", "hash": hash.repeat(64), "platform": null}]);
    let mut body = landed(owner, "local_a", "replayed");
    body["switch_on"] = json!(["pkg:orphan"]);
    body["work"]["gated_base"] = json!("cccc");
    body["work"]["repair_passes"] = key("1");
    body["work"]["replay_passes"] = key("2");

    assert_eq!(post(&mut conn, "/landed", &body, at(5.0)).0, 200);

    assert_eq!(
        check_state::state(&conn, "pkg:orphan").unwrap(),
        Some(CheckState::On)
    );
    let ticket = tickets::load(&conn, owner).unwrap().unwrap();
    assert_eq!(ticket.status, Status::Closed);
}
