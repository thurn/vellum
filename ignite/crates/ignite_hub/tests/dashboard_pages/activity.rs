//! A ticket in progress shows when its worker was last active, because the ticket's own
//! `updated_at` does not move while the worker builds and lands.

use super::{Hub, seeded};

/// The corner of the home page's card for the ticket in progress.
fn corner(hub: &Hub) -> String {
    let home = hub.text("/");
    let card = &home[home.find("href=\"/TQ44S.7.24\"").expect("the card")..];
    let from = card.find("c-card-time").expect("the card's time");
    card[from..from + card[from..].find("</time>").unwrap()].to_owned()
}

fn assert_active(hub: &Hub, at: &str) {
    let corner = corner(hub);
    assert!(corner.contains("Active "), "{corner}");
    assert!(corner.contains(&format!("datetime=\"{at}\"")), "{corner}");
}

fn line(hub: &Hub, session: &str, index: u32, at: &str) {
    hub.conn
        .execute(
            "INSERT INTO transcript_lines (machine, session, turn, line_index, kind, text, at, stored_at)
             VALUES ('m-one', ?1, 1, ?2, 'text', 'Working', ?3, ?3)",
            (session, index, at),
        )
        .unwrap();
}

fn record(hub: &Hub, session: &str, at: &str) {
    hub.conn
        .execute(
            "INSERT INTO records (machine, ticket, session, verb, class, queued_s, wall_s, cpu_s,
                                  peak_mb, ignite, at)
             VALUES ('m-one', 'TQ44S.7.24', ?1, 'land', 'build', 0, 1, 1, 1, 'abc', ?2)",
            (session, at),
        )
        .unwrap();
}

#[test]
fn a_ticket_in_progress_shows_its_workers_latest_activity() {
    let hub = seeded();
    // Nothing since the claim.
    assert_active(&hub, "2026-11-16T19:31:00.000Z");

    line(&hub, "local_ff743711", 1, "2026-11-17T09:00:00.000Z");
    line(&hub, "local_ff743711", 2, "2026-11-17T10:00:00.000Z");
    assert_active(&hub, "2026-11-17T10:00:00.000Z");

    record(&hub, "local_ff743711", "2026-11-17T10:30:00.000Z");
    assert_active(&hub, "2026-11-17T10:30:00.000Z");

    hub.conn
        .execute(
            "INSERT INTO workers (machine, session, app, role, state, ticket, last_running_at)
             VALUES ('m-one', 'local_ff743711', 'claude', 'worker', 'working', 'TQ44S.7.24',
                     '2026-11-17T11:00:00.000Z')",
            [],
        )
        .unwrap();
    assert_active(&hub, "2026-11-17T11:00:00.000Z");

    // Another session's work, such as an earlier holder's, is not this worker's.
    line(&hub, "local_other", 1, "2026-11-17T11:30:00.000Z");
    record(&hub, "local_other", "2026-11-17T11:30:00.000Z");
    assert_active(&hub, "2026-11-17T11:00:00.000Z");

    let page = hub.text("/TQ44S.7.24");
    assert!(page.contains("Worker active"), "{page}");
    assert!(
        page.contains("datetime=\"2026-11-17T11:00:00.000Z\""),
        "{page}"
    );
}

#[test]
fn a_ticket_nobody_is_working_shows_when_it_changed() {
    let hub = seeded();
    let page = hub.text("/TPATH");
    assert!(!page.contains("Worker active"), "{page}");
}
