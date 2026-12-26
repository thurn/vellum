//! The tagged sections of an epic's design, and the vocabulary names that two plans both claim.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::ids::TicketId;
use crate::protocol::tickets::{Graph, Status, Ticket, TicketType};

/// A qualified name, such as `Type::Entry`, in the design sections that live tickets of two
/// top-level epics use, where neither side depends on the other.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Overlap {
    pub name: String,
    /// The owner under the checked epic.
    pub own: TicketId,
    /// The owner under the other epic.
    pub other: TicketId,
}

/// The live tickets that name a section of their parent's design with a `design:` label.
fn users(graph: &Graph) -> impl Iterator<Item = (&Ticket, &TicketId, BTreeSet<&str>)> {
    graph.tickets.iter().filter_map(|node| {
        let ticket = &node.ticket;
        if ticket.status == Status::Closed {
            return None;
        }
        let wanted: BTreeSet<&str> = ticket
            .labels
            .iter()
            .filter_map(|label| label.strip_prefix("design:"))
            // Every ticket is shown the common rules, so citing a name there claims nothing.
            .filter(|id| *id != "common")
            .collect();
        let parent = ticket.parent.as_ref().filter(|_| !wanted.is_empty())?;
        Some((ticket, parent, wanted))
    })
}

/// The epics whose designs [`overlaps`] reads.
#[must_use]
pub fn design_parents(graph: &Graph) -> BTreeSet<TicketId> {
    users(graph).map(|(_, parent, _)| parent.clone()).collect()
}

/// The qualified names that a live ticket under `epic`'s outermost epic and a live ticket of
/// another one both claim in `designs`, without a blocking dependency between the two sides.
/// Whether a name is new is for the caller to decide, against its checkout.
#[must_use]
pub fn overlaps(
    epic: &Ticket,
    graph: &Graph,
    designs: &BTreeMap<TicketId, String>,
) -> Vec<Overlap> {
    let by_id: HashMap<&TicketId, &Ticket> = graph
        .tickets
        .iter()
        .map(|node| (&node.ticket.id, &node.ticket))
        .chain([(&epic.id, epic)])
        .collect();
    let lineage = |id: &TicketId| {
        let mut chain: Vec<&TicketId> = Vec::new();
        let mut next = by_id.get(id).copied();
        while let Some(node) = next.filter(|node| !chain.contains(&&node.id)) {
            chain.push(&node.id);
            next = node.parent.as_ref().and_then(|id| by_id.get(id).copied());
        }
        chain
    };
    let outer = |id: &TicketId| {
        lineage(id)
            .into_iter()
            .rfind(|id| by_id[*id].ticket_type == TicketType::Epic)
    };
    let mut deps: HashMap<&TicketId, Vec<&TicketId>> = HashMap::new();
    for edge in graph.edges.iter().filter(|edge| edge.kind.blocks()) {
        deps.entry(&edge.src).or_default().push(&edge.dst);
    }
    // A dependency of or on an epic holds for every ticket under it.
    let reaches = |from: &TicketId, to: &TicketId| {
        let goal = lineage(to);
        let mut seen = HashSet::new();
        let mut stack = vec![from];
        while let Some(id) = stack.pop() {
            for node in lineage(id) {
                for dep in deps.get(node).into_iter().flatten().copied() {
                    if goal.contains(&dep) {
                        return true;
                    }
                    if seen.insert(dep) {
                        stack.push(dep);
                    }
                }
            }
        }
        false
    };

    // Each name's users, grouped by outermost epic.
    let mut claims: BTreeMap<String, BTreeMap<&TicketId, BTreeSet<&TicketId>>> = BTreeMap::new();
    for (ticket, parent, wanted) in users(graph) {
        let (Some(set), Some(design)) = (outer(&ticket.id), designs.get(parent)) else {
            continue;
        };
        for (id, text) in sections(design) {
            if wanted.contains(id) {
                for name in qualified_names(text) {
                    claims
                        .entry(name)
                        .or_default()
                        .entry(set)
                        .or_default()
                        .insert(&ticket.id);
                }
            }
        }
    }

    let Some(own_set) = outer(&epic.id) else {
        return Vec::new();
    };
    // The owner is a user that waits for no other user of its own plan.
    let owner = |users: &BTreeSet<&TicketId>| {
        users
            .iter()
            .find(|a| !users.iter().any(|b| *a != b && reaches(a, b)))
            .or_else(|| users.first())
            .map(|id| (*id).clone())
    };
    let mut found = Vec::new();
    for (name, sets) in claims {
        let Some(own) = sets.get(own_set) else {
            continue;
        };
        for (set, other) in &sets {
            let linked = own
                .iter()
                .any(|a| other.iter().any(|b| reaches(a, b) || reaches(b, a)));
            if *set == own_set || linked {
                continue;
            }
            if let (Some(own), Some(other)) = (owner(own), owner(other)) {
                found.push(Overlap {
                    name: name.clone(),
                    own,
                    other,
                });
            }
        }
    }
    found
}

/// Every `Type::item` in `text`, taken from the last two segments of a longer path.
fn qualified_names(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == ':'))
        .filter_map(|word| {
            let mut segments = word.trim_matches(':').rsplit("::");
            let item = segments.next()?;
            let owner = segments.next()?;
            let typed = owner.starts_with(|c: char| c.is_ascii_uppercase()) && owner != "Self";
            (typed && !item.is_empty() && !item.contains(':')).then(|| format!("{owner}::{item}"))
        })
        .collect()
}

/// A tagged level-two heading opens a section. Level-one and level-two headings close it,
/// including untagged headings. Fenced examples may themselves contain Markdown headings.
#[must_use]
pub fn sections(design: &str) -> Vec<(&str, &str)> {
    let mut sections = Vec::new();
    let mut open = None;
    let mut fence = None;
    let mut offset = 0;
    for line in design.split_inclusive('\n') {
        let content = line.trim_start_matches(' ');
        let indent = line.len() - content.len();
        if indent <= 3
            && let Some((marker, count)) = fence_start(content)
        {
            if let Some((opened, minimum)) = fence {
                if marker == opened && count >= minimum && content[count..].trim().is_empty() {
                    fence = None;
                }
            } else {
                fence = Some((marker, count));
            }
        }
        if fence.is_none()
            && indent <= 3
            && (content.starts_with("# ") || content.starts_with("## "))
        {
            if let Some((id, start)) = open.take() {
                sections.push((id, design[start..offset].trim_end()));
            }
            if let Some((id, _)) = content
                .strip_prefix("## ")
                .and_then(|title| title.split_once(". "))
                && !id.is_empty()
                && id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
            {
                open = Some((id, offset));
            }
        }
        offset += line.len();
    }
    if let Some((id, start)) = open {
        sections.push((id, design[start..].trim_end()));
    }
    sections
}

fn fence_start(line: &str) -> Option<(u8, usize)> {
    let marker = *line.as_bytes().first()?;
    let count = line.bytes().take_while(|c| *c == marker).count();
    (matches!(marker, b'`' | b'~') && count >= 3).then_some((marker, count))
}
