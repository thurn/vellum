//! Every ticket's place in the tree, which the queue reads for each request.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use rusqlite::Connection;

use ignite_core::ids::TicketId;
use ignite_core::shares::Source;
use ignite_store::Result;
use ignite_store::hub::shared_reads;

use super::{pairs, parse_id};
use crate::upkeep::filing::{SOURCE_FIELDS, allocation_source};

/// The parts of a ticket that place it in a group.
// Each flag is an independent fact about the ticket.
#[allow(clippy::struct_excessive_bools)]
pub(super) struct Node {
    pub(super) parent: Option<TicketId>,
    pub(super) workers: Option<u32>,
    /// Whether the ticket's own allocation makes it urgent ([`ignite_core::shares::urgent`]).
    pub(super) urgent: bool,
    pub(super) source: Option<Source>,
    pub(super) max_workers: Option<u32>,
    pub(super) in_progress: bool,
    pub(super) closed: bool,
    /// An epic, milestone or meta-ticket ([`ignite_core::shares::forms_group`]).
    pub(super) container: bool,
}

/// Every ticket's [`Node`], closed tickets included, and the chains of waiting tickets.
pub(super) struct Tree {
    pub(super) nodes: HashMap<TicketId, Node>,
    /// For each ticket, the live tickets that depend on it.
    pub(super) dependents: HashMap<String, Vec<String>>,
}

impl Tree {
    /// The tree as `conn`'s transaction sees it, read again only after a ticket or an edge
    /// changed.
    pub(super) fn load(conn: &Connection) -> Result<Arc<Tree>> {
        shared_reads::kept(conn, "dispatch tree", Tree::read)
    }

    fn read(conn: &Connection) -> Result<Tree> {
        // A meta-ticket's schedule is what asks for its copies to be worked, so one with no
        // allocation counts as an epic with an allocation of 1. Without that its copies, which
        // have a parent and so are not loose, would wait for an allocation nobody sets.
        let mut statement = conn.prepare(&format!(
            "SELECT id, parent, coalesce(workers, CASE type WHEN 'meta' THEN 1 END), max_workers,
             status, type IN ('epic', 'milestone', 'meta'), coalesce(allocation, 0),
             {SOURCE_FIELDS} FROM tickets"
        ))?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<u32>>(2)?,
                row.get::<_, Option<u32>>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, bool>(5)?,
                row.get::<_, u32>(6)?,
                allocation_source(row, 7)?,
            ))
        })?;
        let mut nodes = HashMap::new();
        let mut live = HashSet::new();
        for row in rows {
            let (id, parent, workers, max_workers, status, container, allocation, source) = row?;
            if status != "closed" {
                live.insert(id.clone());
            }
            nodes.insert(
                parse_id(&id)?,
                Node {
                    parent: parent.as_deref().map(parse_id).transpose()?,
                    workers,
                    urgent: ignite_core::shares::urgent(allocation),
                    source,
                    max_workers,
                    in_progress: status == "in_progress",
                    closed: status == "closed",
                    container,
                },
            );
        }
        let mut dependents: HashMap<String, Vec<String>> = HashMap::new();
        let waits = pairs(
            conn,
            "SELECT dst, src FROM edges WHERE kind IN ('blocks', 'conditional-blocks', 'waits-for')",
        )?;
        for (dst, src) in waits {
            if live.contains(&src) {
                dependents.entry(dst).or_default().push(src);
            }
        }
        Ok(Tree { nodes, dependents })
    }
}
