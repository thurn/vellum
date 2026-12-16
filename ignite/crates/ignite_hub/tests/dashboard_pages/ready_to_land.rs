//! An open ticket whose work is finished and waits to land shows a teal "Ready to land" dot,
//! not the orange "Open" dot of a ticket nobody has started.

use serde_json::json;

use super::{Hub, seeded};

fn create(hub: &mut Hub, title: &str, labels: &[&str], metadata: &serde_json::Value) -> String {
    hub.batch(&json!({"op": "create", "fields": {
        "title": title, "type": "task", "labels": labels, "metadata": metadata}}));
    hub.conn
        .query_row("SELECT id FROM tickets WHERE title = ?1", [title], |row| {
            row.get(0)
        })
        .unwrap()
}

/// A landing gate's record, which is how dispatch knows a saved branch's gate has run.
fn gate_ran(hub: &Hub, ticket: &str) {
    hub.conn
        .execute(
            "INSERT INTO records (machine, ticket, verb, class, queued_s, wall_s, cpu_s, peak_mb,
                                  ignite, at)
             VALUES ('m', ?1, 'land', 'build', 0, 1, 1, 1, 'abc', '2026-11-17T11:00:00.000Z')",
            [ticket],
        )
        .unwrap();
}

#[test]
fn finished_saved_work_is_teal_and_unstarted_work_stays_orange() {
    let mut hub = seeded();
    let held = create(
        &mut hub,
        "Finished and held",
        &[],
        &json!({"saved_branch": "ignite/held", "hold_freeze": true}),
    );
    hub.conn
        .execute(
            "UPDATE tickets SET defer_until = '2026-11-17T18:00:00.000Z' WHERE id = ?1",
            [&held],
        )
        .unwrap();
    gate_ran(&hub, &held);
    let free = create(
        &mut hub,
        "Finished and free",
        &[],
        &json!({"saved_branch": "ignite/free"}),
    );
    gate_ran(&hub, &free);
    // A saved branch whose gate never ran is unfinished, like a ticket with no saved work.
    let ungated = create(
        &mut hub,
        "Saved but not gated",
        &[],
        &json!({"saved_branch": "ignite/ungated"}),
    );
    let fresh = create(&mut hub, "Never started", &[], &json!({}));

    let home = hub.text("/");
    let dot = |page: &str, id: &str| -> String {
        let at = page
            .find(&format!("{id}</"))
            .unwrap_or_else(|| panic!("{id} in {page}"));
        let from = page[at..].find("c-dot").unwrap() + at;
        let end = page[from..].find("</span>").unwrap() + from;
        page[from..end].to_owned()
    };
    let held_dot = dot(&home, &held);
    assert!(held_dot.contains("c-tone-teal"), "{held_dot}");
    assert!(held_dot.contains("Ready to land"), "{held_dot}");
    assert!(
        held_dot.contains("Held until the landings freeze ends"),
        "{held_dot}"
    );
    let free_dot = dot(&home, &free);
    assert!(
        free_dot.contains("c-tone-teal") && !free_dot.contains("Held"),
        "{free_dot}"
    );
    for id in [&ungated, &fresh] {
        let orange = dot(&home, id);
        assert!(
            orange.contains("c-tone-orange") && orange.contains("Open"),
            "{orange}"
        );
    }

    // The ticket's own page says the same.
    let page = hub.text(&format!("/{held}"));
    assert!(
        page.contains("c-tone-teal") && page.contains("Ready to land"),
        "{page}"
    );
    let page = hub.text(&format!("/{fresh}"));
    assert!(!page.contains("Ready to land"), "{page}");
}
