//! The capabilities a ticket needs, which decide the machines that may take it beyond its check
//! families. A machine offers capabilities (`[capabilities]` and `lacks` in `ignite.toml`, see
//! [`crate::config::Capabilities`]) and a ticket needs them, from three sources:
//!
//! - its own `needs:<capability>` labels;
//! - the `needs:` labels of its ancestors, each from the nearest ancestor that has it, so a label
//!   on an epic covers its children, as pins are inherited (see [`crate::pins`]);
//! - the files it changes, through `[capabilities.paths]`;
//! - an `ignite` command in its text that only a fleet machine can run
//!   ([`crate::hub_commands`]), which needs [`HUB_CAPABILITY`]. A ticket whose own labels
//!   include [`COORDINATOR_LABEL`] may name its batch, descendant lists, parent plan check and
//!   attachment uploads; one whose own labels include [`ATTACH_OWN_LABEL`] may name attachment
//!   uploads.
//!
//! A maintenance round (the `maintenance` label) needs nothing for its role: the cloud listener
//! serves it the active tickets and bug reports its playbook reviews, and merges its notes into
//! the playbook's ([`crate::maintenance`]). A round still needs the fleet through any of the
//! sources above, such as a playbook body that names `ignite ticket list`.
//!
//! A `needs:` label whose value is not a declared capability is not a capability need, so a
//! label left from before a capability was declared, or removed, constrains nothing.

use std::collections::HashSet;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::config::Capabilities;
use crate::hub_commands::{self, ATTACH_OWN_LABEL, COORDINATOR_LABEL, HUB_CAPABILITY};
use crate::ids::TicketId;

/// The prefix of a label that says a ticket needs a capability, as in `needs:fleet`.
pub const NEEDS_PREFIX: &str = "needs:";

/// One capability name from `[capabilities]`, such as `fleet`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Capability(String);

impl Capability {
    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The label that says a ticket needs this capability.
    pub fn label(&self) -> String {
        format!("{NEEDS_PREFIX}{}", self.0)
    }
}

impl fmt::Display for Capability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Why a ticket needs a capability.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum NeedSource {
    /// The ticket's own `needs:` label.
    Label,
    /// The `needs:` label of `ticket`, the nearest ancestor that has it.
    Inherited { ticket: TicketId },
    /// The ticket's change touches `file`, which matches `pattern` in `[capabilities.paths]`.
    Path { pattern: String, file: String },
    /// The ticket's text names `command`, which a cloud session is refused.
    Command { command: String },
}

impl fmt::Display for NeedSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Label => f.write_str("label"),
            Self::Inherited { ticket } => write!(f, "inherited from {ticket}"),
            Self::Path { pattern, file } => write!(f, "path {file} matches {pattern}"),
            Self::Command { command } => write!(f, "names {command}, a hub command"),
        }
    }
}

/// A capability a ticket needs and the first source that says so.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Need {
    pub capability: Capability,
    pub source: NeedSource,
}

/// The ticket `id`'s effective needs, one per capability, in the order they were found: its own
/// labels first, then each ancestor's nearest first, then the paths of `files`, then a hub
/// command that `text` (the ticket's body and acceptance) names, which for a ticket whose own
/// labels include [`COORDINATOR_LABEL`] is never `ignite ticket batch`. `lookup` gives a
/// ticket's parent and labels, or `None` for a ticket it does not know, which ends the chain.
/// A chain that loops ends at the first ticket seen twice.
pub fn effective_needs(
    id: &TicketId,
    lookup: impl Fn(&TicketId) -> Option<(Option<TicketId>, Vec<String>)>,
    files: &[String],
    text: &str,
    capabilities: &Capabilities,
) -> Vec<Need> {
    let mut needs: Vec<Need> = Vec::new();
    let add = |needs: &mut Vec<Need>, capability: &str, source: NeedSource| {
        if !needs
            .iter()
            .any(|need| need.capability.as_str() == capability)
        {
            needs.push(Need {
                capability: Capability::new(capability),
                source,
            });
        }
    };
    let mut coordinator = false;
    let mut attach_own = false;
    let mut own_parent = None;
    let mut seen = HashSet::new();
    let mut current = Some(id.clone());
    while let Some(ticket) = current.take() {
        if !seen.insert(ticket.clone()) {
            break;
        }
        let Some((parent, labels)) = lookup(&ticket) else {
            break;
        };
        let own_labels = &ticket == id;
        if own_labels {
            coordinator = labels.iter().any(|label| label == COORDINATOR_LABEL);
            attach_own = labels.iter().any(|label| label == ATTACH_OWN_LABEL);
            own_parent.clone_from(&parent);
        }
        for capability in labels
            .iter()
            .filter_map(|label| label.strip_prefix(NEEDS_PREFIX))
            .filter(|name| capabilities.declares(name))
        {
            let source = if own_labels {
                NeedSource::Label
            } else {
                NeedSource::Inherited {
                    ticket: ticket.clone(),
                }
            };
            add(&mut needs, capability, source);
        }
        current = parent;
    }
    for (capability, pattern, file) in capabilities.derived_from(files) {
        let source = NeedSource::Path {
            pattern: pattern.to_owned(),
            file: file.to_owned(),
        };
        add(&mut needs, capability, source);
    }
    if capabilities.declares(HUB_CAPABILITY)
        && let Some(command) =
            hub_commands::named_in(text, coordinator, attach_own, own_parent.as_ref())
    {
        let source = NeedSource::Command {
            command: command.text(),
        };
        add(&mut needs, HUB_CAPABILITY, source);
    }
    needs
}

#[cfg(test)]
#[path = "needs_tests.rs"]
mod tests;
