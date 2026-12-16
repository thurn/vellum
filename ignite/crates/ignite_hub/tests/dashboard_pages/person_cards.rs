//! The home page's cards for `needs:person` tickets: a ticket whose dependency, or whose
//! ancestor's dependency, is still live is left out, and one whose dependency is closed is shown.

use super::{NOW, seeded};

/// The person card's top: its red dot, then the heading. The ticket lists show the same title
/// after a status dot and a time instead.
fn card(id: &str) -> String {
    format!(
        "<span class=\"c-dot c-tone-red\"></span></div><h3 class=\"c-card-title\">Title of {id}</h3>"
    )
}

fn insert(hub: &super::Hub, id: &str, parent: Option<&str>, status: &str, person: bool) {
    let labels = if person { r#"["needs:person"]"# } else { "[]" };
    hub.conn
        .execute(
            "INSERT INTO tickets (id, parent, title, status, labels, created_at, updated_at, created_by, version)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6, 'Derek', 1)",
            rusqlite::params![id, parent, format!("Title of {id}"), status, labels, NOW],
        )
        .unwrap();
}

fn edge(hub: &super::Hub, src: &str, dst: &str) {
    hub.conn
        .execute(
            "INSERT INTO edges (src, dst, kind) VALUES (?1, ?2, 'blocks')",
            [src, dst],
        )
        .unwrap();
}

#[test]
fn a_person_ticket_waiting_on_a_live_dependency_is_not_shown() {
    let hub = seeded();
    insert(&hub, "TPDEP", None, "open", false);
    insert(&hub, "TPWAIT", None, "open", true);
    edge(&hub, "TPWAIT", "TPDEP");
    let page = hub.text("/");
    assert!(!page.contains(&card("TPWAIT")), "{page}");
}

#[test]
fn a_closed_dependency_does_not_hold_a_person_ticket_back() {
    let hub = seeded();
    insert(&hub, "TPDONE", None, "closed", false);
    insert(&hub, "TPFREE", None, "open", true);
    edge(&hub, "TPFREE", "TPDONE");
    let page = hub.text("/");
    assert!(page.contains(&card("TPFREE")), "{page}");
}

#[test]
fn a_dependency_with_a_live_child_or_on_an_ancestor_holds_a_person_ticket_back() {
    let hub = seeded();
    // A closed epic with a live child still holds back what depends on it.
    insert(&hub, "TPEPIC", None, "closed", false);
    insert(&hub, "TPEPIC.1", Some("TPEPIC"), "open", false);
    insert(&hub, "TPKID", None, "open", true);
    edge(&hub, "TPKID", "TPEPIC");
    // The ancestor's dependency applies to its children.
    insert(&hub, "TPDEP2", None, "open", false);
    insert(&hub, "TPTOP", None, "open", false);
    insert(&hub, "TPTOP.1", Some("TPTOP"), "open", true);
    edge(&hub, "TPTOP", "TPDEP2");
    let page = hub.text("/");
    assert!(!page.contains(&card("TPKID")), "{page}");
    assert!(!page.contains(&card("TPTOP.1")), "{page}");
}

#[test]
fn a_person_ticket_under_a_parked_ancestor_is_not_shown() {
    let hub = seeded();
    insert(&hub, "TPPARK", None, "pending_approval", false);
    insert(&hub, "TPPARK.1", Some("TPPARK"), "open", false);
    insert(&hub, "TPPARK.1.1", Some("TPPARK.1"), "open", true);
    let page = hub.text("/");
    assert!(!page.contains(&card("TPPARK.1.1")), "{page}");
}
