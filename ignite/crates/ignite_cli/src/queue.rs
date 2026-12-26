//! `ignite queue`: the epic queues, whose places the hub turns into weights
//! (`ignite_core::epic_queue`). They are part of the fleet settings, so each edit is a settings
//! write that talks to the hub directly and appears in the fleet's change log.

use std::fmt::Write as _;
use std::path::Path;

use clap::Subcommand;
use serde_json::json;

use ignite_core::epic_queue::{EpicQueue, Position};
use ignite_core::fleet::{FleetSettings, FleetView};
use ignite_core::ids::TicketId;
use ignite_core::protocol::client::{Exit, Reply};

use crate::client::session_from_env;
use crate::ticket::Hub;
use crate::ticket::http::{Failure, Result, usage};

#[derive(Debug, Subcommand)]
pub enum QueueCommand {
    /// Create a queue, or change the weights of one. The epics stay as they are.
    Set {
        name: String,
        /// The weight of the first epic that is open and not parked.
        #[arg(long)]
        top: u32,
        /// The percentage of the place before it that each later place gets, from 1 to 100.
        #[arg(long)]
        step: u32,
        /// The least weight any place gets.
        #[arg(long)]
        floor: u32,
    },
    /// Put an epic at the end of a queue, or by another epic. An epic already in the queue
    /// moves. The place replaces the epic's own allocation; an epic parked at zero stays
    /// parked, and takes no place, until `ignite ticket update <epic> --allocation none`.
    Add {
        name: String,
        epic: String,
        /// Directly before this epic.
        #[arg(long, conflicts_with_all = ["beside", "level_with_first"])]
        before: Option<String>,
        /// In the same place as this epic, with the same weight.
        #[arg(long, conflicts_with = "level_with_first")]
        beside: Option<String>,
        /// Keep this epic level with the first active place, without taking a place in the order.
        #[arg(long)]
        level_with_first: bool,
    },
    /// Take an epic out of its queue. It keeps the weight it had there as its own allocation.
    Remove { epic: String },
    /// Print each queue's epics in order, with the weights in force.
    List,
}

pub fn run(command: &QueueCommand, cwd: &Path) -> Reply {
    let env = |name: &str| std::env::var(name).ok();
    let actor = session_from_env(env).map_or_else(|| "ignite".to_owned(), |id| id.to_string());
    Hub::load(cwd, actor, env)
        .and_then(|hub| execute(&hub, command))
        .unwrap_or_else(Failure::into_reply)
}

pub(crate) fn execute(hub: &Hub, command: &QueueCommand) -> Result<Reply> {
    let epic = |name: &str| -> Result<TicketId> {
        let ticket = hub.get(&["tickets", name], &[])?.json()?;
        let id = ticket["id"].as_str().unwrap_or(name);
        id.parse().map_err(usage)
    };
    let edit = match command {
        QueueCommand::List => None,
        QueueCommand::Set {
            name,
            top,
            step,
            floor,
        } => Some(Edit::Set {
            name: name.clone(),
            numbers: EpicQueue {
                top: *top,
                step: *step,
                floor: *floor,
                level: None,
                places: Vec::new(),
            },
        }),
        QueueCommand::Add {
            name,
            epic: added,
            before,
            beside,
            level_with_first,
        } => Some(Edit::Add {
            name: name.clone(),
            epic: epic(added)?,
            position: match (before, beside, *level_with_first) {
                (Some(other), _, _) => Position::Before(epic(other)?),
                (None, Some(other), _) => Position::Beside(epic(other)?),
                (None, None, true) => Position::LevelWithFirst,
                (None, None, false) => Position::Last,
            },
        }),
        QueueCommand::Remove { epic: removed } => Some(Edit::Remove(epic(removed)?)),
    };
    let read = || -> Result<FleetView> {
        serde_json::from_str(&hub.get(&["fleet"], &[])?.body).map_err(usage)
    };
    let mut view = read()?;
    if let Some(edit) = edit {
        crate::fleet::edit_with(
            |settings| edit.apply(settings),
            view.settings,
            |update| {
                serde_json::from_str(&hub.put_versioned(&["fleet"], &json!(update))?.body)
                    .map_err(usage)
            },
        )?;
        // The weights the edit led to, which only the hub works out.
        view = read()?;
    }
    Ok(Reply {
        exit: Exit::Success,
        text: render(&view),
        json: Some(json!({
            "queues": view.settings.queues.unwrap_or_default(),
            "members": view.queue_members,
        })),
        handle: None,
    })
}

/// An edit with its tickets' IDs read from the hub, which can be applied again to newer settings.
#[derive(Debug)]
enum Edit {
    Set {
        name: String,
        numbers: EpicQueue,
    },
    Add {
        name: String,
        epic: TicketId,
        position: Position,
    },
    Remove(TicketId),
}

impl Edit {
    fn apply(&self, settings: &mut FleetSettings) -> std::result::Result<(), String> {
        let queues = settings.queues.get_or_insert_default();
        match self {
            Self::Set { name, numbers } => {
                let (level, places) = queues
                    .remove(name)
                    .map(|queue| (queue.level, queue.places))
                    .unwrap_or_default();
                let queue = EpicQueue {
                    level,
                    places,
                    ..numbers.clone()
                };
                queues.insert(name.clone(), queue);
            }
            Self::Add {
                name,
                epic,
                position,
            } => {
                let other = queues
                    .iter()
                    .find(|(other, queue)| *other != name && queue.contains(epic));
                if let Some((other, _)) = other {
                    return Err(format!(
                        "{epic} is in the queue `{other}`; run `ignite queue remove {epic}` first"
                    ));
                }
                queues
                    .get_mut(name)
                    .ok_or_else(|| {
                        format!("no queue `{name}`; create it with `ignite queue set {name}`")
                    })?
                    .add(epic, position)?;
            }
            Self::Remove(epic) => {
                if !queues.values_mut().any(|queue| queue.remove(epic)) {
                    return Err(format!("{epic} is in no queue"));
                }
            }
        }
        Ok(())
    }
}

fn render(view: &FleetView) -> String {
    let mut text = String::new();
    for (name, queue) in view.settings.queues.iter().flatten() {
        let _ = writeln!(
            text,
            "{name}: top {}, step {}%, floor {}",
            queue.top, queue.step, queue.floor
        );
        for member in view.queue_members.iter().filter(|m| m.queue == *name) {
            let number = |n: Option<u32>| n.map_or_else(|| "-".to_owned(), |n: u32| n.to_string());
            let _ = write!(
                text,
                "  {:>2}  {:>6}  {}  {}",
                number(member.place),
                number(member.weight),
                member.epic,
                member.title
            );
            if let Some(note) = &member.note {
                let _ = write!(text, "  ({note})");
            }
            text.push('\n');
        }
        if queue.places.is_empty() && queue.level.as_deref().unwrap_or_default().is_empty() {
            text.push_str("  no epics\n");
        }
    }
    if text.is_empty() {
        text.push_str("no queues\n");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(text: &str) -> TicketId {
        TicketId::new(text).unwrap()
    }

    fn set(name: &str, top: u32) -> Edit {
        let numbers = EpicQueue {
            top,
            step: 75,
            floor: 500,
            level: None,
            places: Vec::new(),
        };
        Edit::Set {
            name: name.to_owned(),
            numbers,
        }
    }

    fn add(name: &str, epic: &str) -> Edit {
        Edit::Add {
            name: name.to_owned(),
            epic: id(epic),
            position: Position::Last,
        }
    }

    #[test]
    fn setting_a_queue_again_keeps_its_epics_and_an_epic_joins_one_queue() {
        let mut settings = FleetSettings::default();
        assert!(add("sets", "E1").apply(&mut settings).is_err());
        for edit in [
            set("sets", 8000),
            set("other", 900),
            add("sets", "E1"),
            Edit::Add {
                name: "sets".to_owned(),
                epic: id("E2"),
                position: Position::LevelWithFirst,
            },
            set("sets", 6000),
        ] {
            edit.apply(&mut settings).unwrap();
        }
        let queue = &settings.queues.as_ref().unwrap()["sets"];
        assert_eq!(
            (queue.top, queue.places.len(), queue.level.as_deref()),
            (6000, 1, Some(&[id("E2")][..]))
        );
        let refused = add("other", "E1").apply(&mut settings).unwrap_err();
        assert!(refused.contains("queue `sets`"), "{refused}");
        Edit::Remove(id("E1")).apply(&mut settings).unwrap();
        assert!(Edit::Remove(id("E1")).apply(&mut settings).is_err());
    }
}
