//! Resolve a child ticket's explicit section references against its current parent epic.

use std::collections::BTreeSet;

use ignite_core::design::sections;
use ignite_core::protocol::tickets::{EpicDesign, Ticket};
use rusqlite::Connection;

use super::{Response, load};

pub(super) fn for_ticket(
    conn: &Connection,
    ticket: &Ticket,
) -> Result<Option<EpicDesign>, Response> {
    let wanted: BTreeSet<_> = ticket
        .labels
        .iter()
        .filter_map(|label| label.strip_prefix("design:"))
        .collect();
    let Some(parent) = ticket.parent.as_ref().filter(|_| !wanted.is_empty()) else {
        return Ok(None);
    };
    let epic = load(conn, parent.as_str())?;
    let (text, unresolved) = excerpt(&epic.design, wanted);
    Ok(Some(EpicDesign {
        epic: epic.id,
        text,
        unresolved,
    }))
}

fn excerpt(design: &str, mut wanted: BTreeSet<&str>) -> (String, Vec<String>) {
    let sections = sections(design);
    if sections.iter().any(|(id, _)| *id == "common") {
        wanted.insert("common");
    }
    let mut selected = Vec::new();
    for (id, text) in &sections {
        if wanted.contains(*id) && sections.iter().filter(|(other, _)| other == id).count() == 1 {
            selected.push(*text);
            wanted.remove(*id);
        }
    }
    (
        selected.join("\n\n"),
        wanted.into_iter().map(str::to_owned).collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_the_common_rules_and_exact_named_sections_in_document_order() {
        let design = "# Design\n\n## common. Shared\nFollow these rules.\n\n\
                      ## E1. First\n```md\n## E2. This is an example\n```\n### Details\nKeep them.\n\n\
                      ## An untagged heading\nLeave it out.\n\n\
                      ## E10. Later\nLeave it out.\n\n## E3. Shared helper\nUse the helper.\n";
        let (text, unresolved) = excerpt(design, ["E3", "E1"].into());
        assert_eq!(
            text,
            "## common. Shared\nFollow these rules.\n\n\
             ## E1. First\n```md\n## E2. This is an example\n```\n### Details\nKeep them.\n\n\
             ## E3. Shared helper\nUse the helper."
        );
        assert!(unresolved.is_empty());
    }

    #[test]
    fn reports_missing_and_ambiguous_ids_without_guessing() {
        let design = "## E10. Later\n\n## E2. First copy\n\n## E2. Second copy\n";
        let (text, unresolved) = excerpt(design, ["E1", "E2"].into());
        assert!(text.is_empty());
        assert_eq!(unresolved, ["E1", "E2"]);
    }
}

#[cfg(test)]
mod brief_tests {
    use crate::routes::dispatch::{
        brief,
        tests::{Parent, file_under, open},
    };

    #[test]
    fn tagged_briefs_pick_up_live_parent_edits_and_untagged_briefs_stay_short() {
        let mut conn = open();
        let (parent, children) = file_under(
            &mut conn,
            Parent::Epic(Some(1)),
            &[
                ("with design", &["design:dash"], &[]),
                ("ordinary", &[], &[]),
            ],
        );
        let parent = parent.unwrap();
        let update = |value: &str| {
            conn.execute(
                "UPDATE tickets SET design = ?1 WHERE id = ?2",
                [
                    format!("## common. Rules\nBoth players.\n\n## dash. Dash\n{value}\n\n## warp. Warp\nSeparate."),
                    parent.to_string(),
                ],
            )
            .unwrap();
        };
        for value in ["Before edit.", "After edit."] {
            update(value);
            let scoped = brief(&conn, children[0].as_str())
                .ok()
                .unwrap()
                .epic_design
                .unwrap();
            assert_eq!(scoped.epic, parent);
            assert_eq!(
                scoped.text,
                format!("## common. Rules\nBoth players.\n\n## dash. Dash\n{value}")
            );
            assert!(scoped.unresolved.is_empty());
        }
        assert!(
            brief(&conn, children[1].as_str())
                .ok()
                .unwrap()
                .epic_design
                .is_none()
        );
    }
}
