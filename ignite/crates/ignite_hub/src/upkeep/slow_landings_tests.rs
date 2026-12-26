use ignite_core::protocol::tickets::{BatchRequest, Operation, Status};
use ignite_store::hub::{batch, open_in_memory, tickets};
use rusqlite::params;
use serde_json::json;

use super::*;

fn base_time() -> Timestamp {
    // 2026-12-25 5:30 PM Pacific (PST = UTC-8).
    Timestamp::parse("2026-12-26T01:30:00.000Z").unwrap()
}

struct SeedLanding<'a> {
    id: &'a str,
    machine: &'a str,
    claimed_at: Timestamp,
    landed_at: Timestamp,
    duration_min: f64,
    records: &'a [(&'a str, &'a str, f64, f64)], // (verb, family, wall_s, queued_s)
    landed_json: Option<String>,
}

fn seed_landing(conn: &Connection, item: &SeedLanding<'_>) {
    conn.execute(
        "INSERT INTO tickets
            (id, title, status, priority, created_at, created_by, updated_at, version,
             machine, claimed_at, landed_at, landed)
         VALUES (?1, ?2, 'closed', 2, ?3, 'test', ?4, 1, ?5, ?3, ?4, ?6)",
        params![
            item.id,
            format!("Ticket {}", item.id),
            item.claimed_at.to_string(),
            item.landed_at.to_string(),
            item.machine,
            item.landed_json,
        ],
    )
    .unwrap();

    // First record starts at `landed_at - duration_min`.
    let first_start = item.landed_at.plus_seconds(-item.duration_min * 60.0);
    for (i, (verb, family, wall_s, queued_s)) in item.records.iter().enumerate() {
        let rec_at = if i == 0 {
            first_start.plus_seconds(wall_s + queued_s)
        } else {
            item.landed_at.plus_seconds(-10.0)
        };
        conn.execute(
            "INSERT INTO records
                (machine, ticket, verb, class, family, queued_s, wall_s, cpu_s,
                 peak_mb, ignite, at)
             VALUES (?1, ?2, ?3, 'land', ?4, ?5, ?6, 1.0, 100, 'abc1234', ?7)",
            params![
                item.machine,
                item.id,
                verb,
                family,
                queued_s,
                wall_s,
                rec_at.to_string(),
            ],
        )
        .unwrap();
    }
}

fn seed_window(
    conn: &Connection,
    prefix: &str,
    now: Timestamp,
    baseline: (usize, f64),
    recent: (usize, f64),
    with_ignite_commit: bool,
) {
    let (baseline_count, baseline_min) = baseline;
    let (recent_count, recent_min) = recent;
    let recent_start = now.plus_seconds(-RECENT_SECONDS);
    // Spread baseline tickets across the 24 hours before `recent_start`.
    for i in 0..baseline_count {
        let id = format!("{prefix}B{i:03}");
        let machine = if i % 2 == 0 { "cloud-b" } else { "m-fleet" };
        // Place one ticket in the 3 hours before the rise (4 PM PT = 00:00Z) if requested.
        let landed_at = if i == 0 && with_ignite_commit {
            Timestamp::parse("2026-12-25T22:30:00.000Z").unwrap()
        } else {
            recent_start.plus_seconds(-3_600.0 - (i as f64) * 2_400.0)
        };
        let claimed_at = landed_at.plus_seconds(-(baseline_min + 10.0) * 60.0);
        let landed_json = if i == 0 && with_ignite_commit {
            Some(
                json!({
                    "commits": ["abcdef1234567890"],
                    "files": ["ignite/crates/ignite_hub/src/upkeep/mod.rs"]
                })
                .to_string(),
            )
        } else {
            Some(
                json!({
                    "commits": [format!("000000000000{i:04}")],
                    "files": ["engine/crates/foo/src/lib.rs"]
                })
                .to_string(),
            )
        };
        seed_landing(
            conn,
            &SeedLanding {
                id: &id,
                machine,
                claimed_at,
                landed_at,
                duration_min: baseline_min,
                records: &[
                    ("land", "clippy", 60.0, 0.0),
                    ("wait", "land:cores", 30.0, 0.0),
                    ("cached", "rust", 300.0, 0.0),
                    ("disk-sample", "land", 300.0, 0.0),
                ],
                landed_json,
            },
        );
    }

    // Place recent tickets in the last 2 hours (after 4 PM PT = 00:00Z).
    for i in 0..recent_count {
        let id = format!("{prefix}R{i:03}");
        let machine = if i % 3 == 0 { "m-fleet" } else { "cloud-r" };
        let landed_at = now.plus_seconds(-((i as f64) * 400.0 + 60.0));
        let dur = recent_min + (i as f64) * 2.0;
        let claimed_at = landed_at.plus_seconds(-(dur + 10.0) * 60.0);
        seed_landing(
            conn,
            &SeedLanding {
                id: &id,
                machine,
                claimed_at,
                landed_at,
                duration_min: dur,
                records: &[
                    ("land", "oracle", 600.0, 60.0),
                    ("wait", "land:cores", 480.0, 0.0),
                    ("land", "clippy", 420.0, 0.0),
                    ("land", "client-clippy", 300.0, 0.0),
                    ("wait", "land:build-outputs", 240.0, 0.0),
                    ("land", "minor-fam", 60.0, 0.0),
                    ("cached", "rust", 900.0, 0.0),
                    ("disk-sample", "land", 900.0, 0.0),
                ],
                landed_json: None,
            },
        );
    }
}

fn close_ticket(conn: &mut Connection, id: &str, now: Timestamp) {
    let close = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![Operation::Close {
            id: id.to_owned(),
            reason: "Fixed the slow check".to_owned(),
            include_ready: false,
        }],
    };
    batch::apply(conn, &close, "cli-worker", "m-1", now).unwrap();
}

#[test]
fn jump_past_rule_files_one_p0_ticket_with_required_details() {
    let mut conn = open_in_memory().unwrap();
    let now = base_time();
    seed_window(&conn, "T", now, (20, 20.0), (8, 50.0), true);

    let filed = file(&mut conn, now).unwrap();
    assert_eq!(filed.len(), 1);
    let ticket = tickets::load(&conn, &filed[0].ticket).unwrap().unwrap();
    assert_eq!(ticket.priority, 0);
    assert_eq!(ticket.status, Status::Open);
    assert_eq!(ticket.allocation, Some(1000));
    assert!(ticket.labels.iter().any(|l| l == HUB_LABEL));
    assert!(ticket.labels.iter().any(|l| l == "tier:high"));
    assert!(!ticket.labels.iter().any(|l| l.starts_with("machine:")));

    let body = &ticket.body;
    assert!(body.contains("20.0 minutes"), "{body}");
    assert!(body.contains("57.0 minutes"), "{body}");
    assert!(body.contains("Pacific"), "{body}");
    assert!(body.contains("- cloud:"), "{body}");
    assert!(body.contains("- fleet:"), "{body}");
    assert!(body.contains("`oracle`"), "{body}");
    assert!(body.contains("`land:cores`"), "{body}");
    assert!(body.contains("`clippy`"), "{body}");
    assert!(body.contains("`client-clippy`"), "{body}");
    assert!(body.contains("`land:build-outputs`"), "{body}");
    // 6th smallest growing family and excluded verbs must not appear.
    assert!(!body.contains("`minor-fam`"), "{body}");
    assert!(!body.contains("`rust`"), "{body}");
    assert!(!body.contains("`land`:"), "{body}");
    // Slowest 5 tickets (TR007 down to TR003); TR000 is fastest and should not appear.
    assert!(body.contains("- TR007:"), "{body}");
    assert!(body.contains("- TR003:"), "{body}");
    assert!(!body.contains("- TR000:"), "{body}");
    // Ignite commit from 3 hours before the rise.
    assert!(body.contains("TB000"), "{body}");
    assert!(body.contains("abcdef12"), "{body}");
    assert!(body.contains("gaps between a landing's records"), "{body}");

    // A second pass in the same episode files none (both within 10 min and after).
    assert!(file(&mut conn, now.plus_seconds(300.0)).unwrap().is_empty());
    assert!(file(&mut conn, now.plus_seconds(700.0)).unwrap().is_empty());
}

#[test]
fn body_includes_git_command_when_hub_knows_no_ignite_commits() {
    let mut conn = open_in_memory().unwrap();
    let now = base_time();
    seed_window(&conn, "T", now, (20, 20.0), (8, 50.0), false);

    let filed = file(&mut conn, now).unwrap();
    assert_eq!(filed.len(), 1);
    let ticket = tickets::load(&conn, &filed[0].ticket).unwrap().unwrap();
    assert!(ticket.body.contains("git log --oneline"), "{}", ticket.body);
    assert!(
        ticket
            .body
            .contains("origin/staging -- ignite/ ignite.toml ignite/checks/"),
        "{}",
        ticket.body
    );
}

#[test]
fn non_firing_cases_file_nothing() {
    let now = base_time();

    // Too few recent landings (7 < 8).
    let mut conn = open_in_memory().unwrap();
    seed_window(&conn, "T", now, (20, 20.0), (7, 50.0), false);
    assert!(file(&mut conn, now).unwrap().is_empty());

    // Too few baseline landings (19 < 20).
    let mut conn = open_in_memory().unwrap();
    seed_window(&conn, "T", now, (19, 20.0), (8, 50.0), false);
    assert!(file(&mut conn, now).unwrap().is_empty());

    // Recent median under 30 minutes even though more than 2x baseline (10m -> 22m).
    let mut conn = open_in_memory().unwrap();
    seed_window(&conn, "T", now, (20, 10.0), (8, 22.0), false);
    assert!(file(&mut conn, now).unwrap().is_empty());

    // Small rise (< 2x) even though >= 30 minutes (25m -> 40m).
    let mut conn = open_in_memory().unwrap();
    seed_window(&conn, "T", now, (20, 25.0), (8, 40.0), false);
    assert!(file(&mut conn, now).unwrap().is_empty());
}

#[test]
fn episode_requires_closed_ticket_and_four_false_hours_before_refiling() {
    let mut conn = open_in_memory().unwrap();
    let t0 = base_time();
    seed_window(&conn, "E1", t0, (20, 20.0), (8, 50.0), false);

    let first = file(&mut conn, t0).unwrap();
    assert_eq!(first.len(), 1);
    let first_id = first[0].ticket.clone();

    // Close the ticket while the rule is still true: still same episode, files none.
    close_ticket(&mut conn, &first_id, t0.plus_seconds(1_200.0));
    assert!(
        file(&mut conn, t0.plus_seconds(1_800.0))
            .unwrap()
            .is_empty()
    );

    // Advance 3 hours so the recent 2h window has no landings -> rule becomes false.
    let t_false_start = t0.plus_seconds(3.0 * 3_600.0);
    assert!(file(&mut conn, t_false_start).unwrap().is_empty());

    // Flicker back true after only 3 hours false -> resets clear timer, files none.
    let t_flicker = t_false_start.plus_seconds(3.0 * 3_600.0);
    seed_window(&conn, "EF", t_flicker, (20, 15.0), (8, 45.0), false);
    assert!(file(&mut conn, t_flicker).unwrap().is_empty());

    // Go false again 3 hours later, and stay false for a full 4 hours.
    let t_false_again = t_flicker.plus_seconds(3.0 * 3_600.0);
    assert!(file(&mut conn, t_false_again).unwrap().is_empty());
    let t_cleared = t_false_again.plus_seconds(4.0 * 3_600.0);
    assert!(file(&mut conn, t_cleared).unwrap().is_empty());

    // New jump 15 minutes later files a second ticket.
    let t_new = t_cleared.plus_seconds(900.0);
    seed_window(&conn, "E2", t_new, (20, 15.0), (8, 45.0), false);
    let second = file(&mut conn, t_new).unwrap();
    assert_eq!(second.len(), 1);
    assert_ne!(second[0].ticket, first_id);

    // Leave the second ticket OPEN, let the rule stay false for 4 hours, then jump again:
    // none is filed while an earlier slow-landings ticket is open.
    let t_false_3 = t_new.plus_seconds(3.0 * 3_600.0);
    assert!(file(&mut conn, t_false_3).unwrap().is_empty());
    let t_cleared_3 = t_false_3.plus_seconds(4.0 * 3_600.0);
    assert!(file(&mut conn, t_cleared_3).unwrap().is_empty());
    let t_third = t_cleared_3.plus_seconds(900.0);
    seed_window(&conn, "E3", t_third, (20, 15.0), (8, 45.0), false);
    assert!(file(&mut conn, t_third).unwrap().is_empty());
}

#[test]
fn landing_records_before_claimed_at_are_ignored() {
    let mut conn = open_in_memory().unwrap();
    let now = base_time();
    // Seed a non-firing window (20m baseline, 20m recent), then add a much older landing record
    // before `claimed_at` on every recent ticket. If pre-claim records were counted, the recent
    // median would jump to 120m and falsely fire.
    seed_window(&conn, "P", now, (20, 20.0), (8, 20.0), false);
    for i in 0..8 {
        let id = format!("PR{i:03}");
        let old_at = now.plus_seconds(-3.0 * 3_600.0);
        conn.execute(
            "INSERT INTO records
                (machine, ticket, verb, class, family, queued_s, wall_s, cpu_s,
                 peak_mb, ignite, at)
             VALUES ('cloud-r', ?1, 'land', 'land', 'clippy', 0.0, 60.0, 1.0, 100, 'abc1234', ?2)",
            params![id, old_at.to_string()],
        )
        .unwrap();
    }
    assert!(file(&mut conn, now).unwrap().is_empty());
}
