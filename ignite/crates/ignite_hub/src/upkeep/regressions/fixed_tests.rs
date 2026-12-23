use rusqlite::{Connection, params};

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, InputHash, MachineId};
use ignite_core::protocol::hub::{ResultKey, TipState, TipVerified};
use ignite_core::time::Timestamp;
use ignite_core::traits::Clock;
use ignite_store::hub::{self, tips};

use super::{MissedTips, mark_fixed_since};
use crate::upkeep::tests::start;

/// A regression on macOS whose ticket landed and closed at `at`.
fn closed_regression(conn: &Connection, check: &str, at: Timestamp) {
    let ticket = format!("T-{check}");
    conn.execute(
        "INSERT INTO tickets (id, title, status, priority, type, created_at, created_by,
                              updated_at, version, landed_at, closed_at)
         VALUES (?1, ?1, 'closed', 0, 'bug', ?2, 'a', ?2, 1, ?2, ?2)",
        params![ticket, at.to_string()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state, platform)
         VALUES (?1, ?2, 'bbbb', 'aaaa', 'reopened', 'macos')",
        [check, &ticket],
    )
    .unwrap();
}

/// Reports `sha` verified, adding the macOS passes of `checks` to those it already lists.
fn verified(conn: &Connection, sha: &str, checks: &[&str], at: Timestamp) {
    tips::seen(conn, sha, at).unwrap();
    let passes = checks
        .iter()
        .map(|check| ResultKey {
            check: CheckName::new(*check).unwrap(),
            hash: InputHash::new("a".repeat(64)).unwrap(),
            platform: Some(Os::Macos),
        })
        .collect();
    tips::verified(
        conn,
        &TipVerified {
            commit: Commit::new(sha).unwrap(),
            machine: MachineId::new("m-1").unwrap(),
            state: TipState::Verified,
            regression_passes: Some(passes),
            regression_absences: None,
            regression_listed: None,
            failed_descendant: None,
            failure: None,
        },
        at,
    )
    .unwrap();
}

/// The hub spent a core all day on parsing the same lists of passes once for each regression in
/// every pass of upkeep.
#[test]
fn a_hundred_regressions_read_each_tips_passes_once_and_then_not_again() {
    let clock = start();
    let conn = hub::open_in_memory().unwrap();
    for n in 0..100 {
        closed_regression(&conn, &format!("ui:{n}"), clock.now());
    }
    for n in 0..20 {
        clock.advance(60.0);
        verified(&conn, &format!("{n:04}"), &["ui:other"], clock.now());
    }
    let mut missed = MissedTips::default();
    assert!(mark_fixed_since(&conn, &mut missed).unwrap().is_empty());
    assert_eq!(missed.reads, 20);
    assert!(mark_fixed_since(&conn, &mut missed).unwrap().is_empty());
    assert_eq!(missed.reads, 20, "nothing changed, so no list is read");

    // A new tip is the only one read, and it settles two regressions at once.
    clock.advance(60.0);
    verified(&conn, "2000", &["ui:3", "ui:42"], clock.now());
    let fixed = mark_fixed_since(&conn, &mut missed).unwrap();
    assert_eq!(fixed, ["ui:3", "ui:42"]);
    assert_eq!(missed.reads, 21);
}

#[test]
fn a_pass_added_to_a_tip_already_read_still_marks_its_regression_fixed() {
    let clock = start();
    let conn = hub::open_in_memory().unwrap();
    closed_regression(&conn, "ui:late", clock.now());
    clock.advance(60.0);
    verified(&conn, "2222", &["ui:other"], clock.now());
    let mut missed = MissedTips::default();
    assert!(mark_fixed_since(&conn, &mut missed).unwrap().is_empty());

    clock.advance(60.0);
    verified(&conn, "2222", &["ui:late"], clock.now());
    assert_eq!(mark_fixed_since(&conn, &mut missed).unwrap(), ["ui:late"]);
}

#[test]
fn a_regression_closed_later_is_looked_up_at_a_tip_already_read() {
    let clock = start();
    let conn = hub::open_in_memory().unwrap();
    let landed = clock.now();
    closed_regression(&conn, "ui:first", landed);
    clock.advance(60.0);
    verified(&conn, "2222", &["ui:second"], clock.now());
    let mut missed = MissedTips::default();
    assert!(mark_fixed_since(&conn, &mut missed).unwrap().is_empty());

    // Its fix landed before the tip, but its ticket closed only now.
    closed_regression(&conn, "ui:second", landed);
    assert_eq!(mark_fixed_since(&conn, &mut missed).unwrap(), ["ui:second"]);
}
