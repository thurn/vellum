//! The `ignite` commands that only a fleet machine can run, because they read or change the
//! hub's private data, which a cloud session's token does not reach. The cloud listener serves a
//! cloud session only the routes in [`crate::protocol::cloud::CLOUD_ROUTES`]: reading any
//! ticket, commenting, filing tickets and updating its own ticket's notes, estimates and
//! labels, reading a maintenance round's context and merging the round's notes into its
//! playbook (`ignite ticket maintenance`, see [`crate::maintenance`]), and handing back or
//! closing its own ticket. So a maintenance round whose text names none of these commands may
//! run in the cloud, while one that names `ignite ticket list` stays on the fleet.
//!
//! Two parts of Ignite read [`HUB_COMMANDS`]. In a cloud session the `ignite` executable
//! refuses a command the table marks [`Refusal::Whole`] before it sends anything, and says to
//! release the ticket with `--needs` [`HUB_CAPABILITY`]. Dispatch treats a ticket whose text
//! names any command in the table as needing [`HUB_CAPABILITY`], which the cloud never offers,
//! except for the scoped commands served for a ticket labeled [`COORDINATOR_LABEL`] or
//! [`ATTACH_OWN_LABEL`].
//!
//! Seen in the week to Dec 11, 2026: 10 of the 23 cloud sessions that released their ticket with
//! a `needs:` label did so because the work named one of these commands, such as a scheduled
//! vizier round that reads `ignite ledger` and `ignite fleet`, or a cleanup that closes other
//! tickets with `ignite ticket close`. Each held a cloud slot for 20 to 60 minutes before a fleet
//! machine took it over.

use crate::ids::TicketId;

/// The capability a ticket that names a hub command needs: the hub's private data and the fleet
/// commands, which every fleet machine offers and the cloud does not.
pub const HUB_CAPABILITY: &str = "fleet";

/// The label a fleet writer puts on a ticket whose work is to coordinate new work: to file
/// tickets, make itself wait on them, and lower its own reserve of unfiled work, all in one
/// `ignite ticket batch`. The cloud listener serves exactly that batch (`create`s, `update`s of
/// the session's own notes and estimates, and `dep_add`s that make the session's own ticket wait
/// on a ticket created earlier in the same batch), but only to a ticket with this label. So
/// dispatch lets such a ticket name [`COORDINATOR_COMMAND`] and still run in the cloud. A cloud
/// session cannot add or remove the label on its own ticket.
pub const COORDINATOR_LABEL: &str = "coordinator";

/// A coordinator files its work in one batch.
pub const COORDINATOR_COMMAND: &[&str] = &["ticket", "batch"];

/// The label a fleet writer puts on a ticket whose cloud session may upload attachments to its
/// own held ticket only (for example, a shard returning a gzipped report bundle for a
/// coordinator to download). Unlike [`COORDINATOR_LABEL`], it grants no parent-ticket upload,
/// batch dependency, cross-epic list or plan-check rights. A cloud session cannot add or remove
/// the label on its own ticket.
pub const ATTACH_OWN_LABEL: &str = "attach-own";

/// Attaching files to a ticket: served in the cloud only for [`COORDINATOR_LABEL`] (own ticket
/// or direct parent) and [`ATTACH_OWN_LABEL`] (own ticket only).
pub const ATTACH_COMMAND: &[&str] = &["ticket", "attach"];

/// How much of a command a cloud session is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Every use: the command reads or writes only the hub's private routes.
    Whole,
    /// Most uses, but not all: `ignite ticket update` of the session's own notes, estimates and
    /// labels, or an `ignite ticket batch` that only files tickets and updates the session's own
    /// ticket, goes through the cloud listener. So the `ignite` executable leaves the hub to refuse the rest, while dispatch
    /// still keeps a ticket that names the command off the cloud: a ticket's text names such a
    /// command almost always to change other tickets.
    Partly,
}

/// One command: its words after `ignite`, and how much of it the cloud refuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HubCommand {
    pub words: &'static [&'static str],
    pub refusal: Refusal,
}

impl HubCommand {
    /// The command as it is typed, such as `ignite ticket close`.
    pub fn text(&self) -> String {
        format!("ignite {}", self.words.join(" "))
    }
}

const fn whole(words: &'static [&'static str]) -> HubCommand {
    HubCommand {
        words,
        refusal: Refusal::Whole,
    }
}

const fn partly(words: &'static [&'static str]) -> HubCommand {
    HubCommand {
        words,
        refusal: Refusal::Partly,
    }
}

/// Every command a cloud session is refused, wholly or in part. `ignite close` and
/// `ignite release` of the session's own ticket, `ignite ticket show`, `comment`, `create`,
/// `attachment` and `maintenance`, and `ignite tell` all work in a cloud session, so none is
/// here.
pub const HUB_COMMANDS: &[HubCommand] = &[
    whole(&["ledger"]),
    whole(&["fleet"]),
    whole(&["queue"]),
    whole(&["status"]),
    whole(&["flaky"]),
    partly(&["list"]),
    partly(&["ticket", "list"]),
    partly(&["plan", "check"]),
    whole(&["ticket", "close"]),
    partly(&["ticket", "dep"]),
    partly(&["ticket", "update"]),
    partly(&["ticket", "batch"]),
    partly(ATTACH_COMMAND),
];

/// Only an unfiltered list below one named epic can go to the cloud listener.
fn descendants(args: &[&str]) -> bool {
    match args {
        ["--ancestor", id] => !id.is_empty() && !id.starts_with('-'),
        [flag] => flag
            .strip_prefix("--ancestor=")
            .is_some_and(|id| !id.is_empty()),
        _ => false,
    }
}

fn list(command: &HubCommand) -> bool {
    matches!(command.words, ["list"] | ["ticket", "list"])
}

/// Only `dep add` for a plain non-external `blocks` edge can go to the cloud listener.
fn plain_dep_add(args: &[&str]) -> bool {
    let Some((&"add", rest)) = args.split_first() else {
        return false;
    };
    let mut iter = rest.iter();
    while let Some(arg) = iter.next() {
        if *arg == "--external" {
            return false;
        }
        if *arg == "--kind" {
            if iter.next().copied() != Some("blocks") {
                return false;
            }
        } else if let Some(kind) = arg.strip_prefix("--kind=")
            && kind != "blocks"
        {
            return false;
        }
    }
    true
}

fn dep(command: &HubCommand) -> bool {
    command.words == ["ticket", "dep"]
}

/// The command in [`HUB_COMMANDS`] that `args` (the words after the program name, global
/// flags such as `--json` included) runs and that a cloud session is refused whole, if any.
pub fn refused_whole<S: AsRef<str>>(args: &[S]) -> Option<&'static HubCommand> {
    let words: Vec<&str> = args
        .iter()
        .map(AsRef::as_ref)
        .skip_while(|arg| arg.starts_with('-'))
        .filter(|arg| *arg != "--json")
        .collect();
    HUB_COMMANDS.iter().find(|command| {
        words.starts_with(command.words)
            && (command.refusal == Refusal::Whole
                || list(command) && !descendants(&words[command.words.len()..])
                || dep(command) && !plain_dep_add(&words[command.words.len()..]))
    })
}

/// The first command in [`HUB_COMMANDS`] that `text` names in a code span, such as
/// `` `ignite ledger --hours 24` `` or `` `ignite ticket close X` ``, or on a line that starts
/// with it, as in a fenced block. Prose that only mentions a command's name (the ledger, the
/// fleet view) names none. For a `coordinator` (a ticket labeled [`COORDINATOR_LABEL`]),
/// ignore its batch, descendant lists, checks of its own parent and attachment uploads. For a
/// ticket labeled [`ATTACH_OWN_LABEL`], ignore attachment uploads only.
pub fn named_in(
    text: &str,
    coordinator: bool,
    attach_own: bool,
    parent: Option<&TicketId>,
) -> Option<&'static HubCommand> {
    let spans = text
        .split('`')
        .skip(1)
        .step_by(2)
        .chain(text.lines().map(str::trim_start));
    for span in spans {
        let mut words = span.split_whitespace();
        if words.next() != Some("ignite") {
            continue;
        }
        let rest: Vec<&str> = words.filter(|word| *word != "--json").collect();
        let Some(command) = HUB_COMMANDS
            .iter()
            .find(|command| rest.starts_with(command.words))
        else {
            continue;
        };
        let args = &rest[command.words.len()..];
        if list(command) && descendants(args) || dep(command) && plain_dep_add(args) {
            continue;
        }
        if (coordinator || attach_own) && command.words == ATTACH_COMMAND {
            continue;
        }
        if coordinator
            && (command.words == COORDINATOR_COMMAND
                || command.words == ["plan", "check"]
                    && parent.is_some_and(|id| {
                        args.first()
                            .is_some_and(|arg| arg.eq_ignore_ascii_case(id.as_str()))
                    }))
        {
            continue;
        }
        return Some(command);
    }
    None
}

#[cfg(test)]
#[path = "hub_commands_tests.rs"]
mod tests;
