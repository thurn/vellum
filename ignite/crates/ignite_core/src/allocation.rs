//! Which weight is in force for a ticket and why: its own allocation, its place in an epic queue
//! ([`crate::epic_queue`]), or a temporary allocation with an end.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::ids::TicketId;
use crate::time::Timestamp;

/// The metadata key of a ticket whose allocation is temporary; its value is a [`Temporary`].
pub const TEMPORARY_KEY: &str = "temporary_allocation";

/// When a temporary allocation ends.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Until {
    Time(Timestamp),
    /// When this ticket is claimed or closed.
    Ticket(TicketId),
}

impl fmt::Display for Until {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Time(at) => write!(f, "until {at}"),
            Self::Ticket(id) => write!(f, "until {id} is claimed or closed"),
        }
    }
}

/// A temporary allocation, which `ignite ticket update --allocation <n> --until <end>` sets and
/// hub upkeep ends. Any later edit of the allocation removes it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Temporary {
    pub until: Until,
    /// The ticket's own allocation before it, which comes back at the end.
    pub restore: Option<u32>,
    /// When it was set. Only a claim or a close after this ends it.
    pub since: Timestamp,
}

/// The weight in force for a ticket, and its source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InForce {
    /// `None` when the ticket has no weight of its own, so its parent's or its pool's applies.
    pub weight: Option<u32>,
    pub source: Source,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "from", rename_all = "snake_case")]
pub enum Source {
    Own,
    Queue {
        queue: String,
        /// Its place among the active epics, or `None` while it takes none.
        place: Option<u32>,
    },
    Temporary {
        until: Until,
        /// The allocation that comes back.
        restore: Option<u32>,
        /// The queue whose place it replaces.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        queue: Option<String>,
    },
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Own => write!(f, "its own allocation"),
            Self::Queue {
                queue,
                place: Some(place),
            } => write!(f, "place {place} in the queue {queue}"),
            Self::Queue { queue, place: None } => {
                write!(f, "in the queue {queue}, where it takes no place now")
            }
            Self::Temporary {
                until,
                restore,
                queue,
            } => {
                write!(f, "temporary {until}, then ")?;
                match (restore, queue) {
                    (Some(0), _) => write!(f, "parked at 0"),
                    (_, Some(queue)) => write!(f, "its place in the queue {queue}"),
                    (Some(weight), None) => write!(f, "{weight}"),
                    (None, None) => write!(f, "none of its own"),
                }
            }
        }
    }
}

impl fmt::Display for InForce {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.weight {
            Some(weight) => write!(f, "{weight} ({})", self.source),
            None => write!(f, "none of its own, so its parent's or its pool's applies"),
        }
    }
}
