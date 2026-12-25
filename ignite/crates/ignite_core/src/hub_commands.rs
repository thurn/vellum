//! The `ignite` commands that only a fleet machine can run, because they read or change the
//! fleet itself: its machines, settings, queue and spending. A cloud session's token does not
//! reach those routes. It reaches every ticket command a worker needs, so no `ignite ticket`
//! command is here.
//!
//! Two parts of Ignite read [`HUB_COMMANDS`]. In a cloud session the `ignite` executable
//! refuses a command in the table before it sends anything, and says to release the ticket with
//! `--needs` [`HUB_CAPABILITY`]. Dispatch treats a ticket whose text names any command in the
//! table as needing [`HUB_CAPABILITY`], which the cloud never offers.
//!
//! Seen in the week to Dec 11, 2026: 10 of the 23 cloud sessions that released their ticket with
//! a `needs:` label did so because the work named a command the cloud refused, such as a
//! scheduled vizier round that reads `ignite ledger` and `ignite fleet`. Each held a cloud slot
//! for 20 to 60 minutes before a fleet machine took it over.

/// The capability a ticket that names a hub command needs: the hub's private data and the fleet
/// commands, which every fleet machine offers and the cloud does not.
pub const HUB_CAPABILITY: &str = "fleet";

/// One command, as its words after `ignite`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HubCommand {
    pub words: &'static [&'static str],
}

impl HubCommand {
    /// The command as it is typed, such as `ignite ledger`.
    pub fn text(&self) -> String {
        format!("ignite {}", self.words.join(" "))
    }
}

/// Every command a cloud session is refused.
pub const HUB_COMMANDS: &[HubCommand] = &[
    HubCommand { words: &["ledger"] },
    HubCommand { words: &["fleet"] },
    HubCommand { words: &["queue"] },
    HubCommand { words: &["status"] },
    HubCommand { words: &["flaky"] },
];

/// The command in [`HUB_COMMANDS`] that `args` (the words after the program name, global
/// flags such as `--json` included) runs, if any.
pub fn refused<S: AsRef<str>>(args: &[S]) -> Option<&'static HubCommand> {
    let words: Vec<&str> = args
        .iter()
        .map(AsRef::as_ref)
        .skip_while(|arg| arg.starts_with('-'))
        .collect();
    find(&words)
}

/// The first command in [`HUB_COMMANDS`] that `text` names in a code span, such as
/// `` `ignite ledger --hours 24` ``, or on a line that starts with it, as in a fenced block.
/// Prose that only mentions a command's name (the ledger, the fleet view) names none.
pub fn named_in(text: &str) -> Option<&'static HubCommand> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .chain(text.lines().map(str::trim_start))
        .find_map(|span| {
            let mut words = span.split_whitespace();
            if words.next() != Some("ignite") {
                return None;
            }
            let rest: Vec<&str> = words.filter(|word| *word != "--json").collect();
            find(&rest)
        })
}

fn find(words: &[&str]) -> Option<&'static HubCommand> {
    HUB_COMMANDS
        .iter()
        .find(|command| words.starts_with(command.words))
}

#[cfg(test)]
#[path = "hub_commands_tests.rs"]
mod tests;
