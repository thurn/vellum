//! The wall time between a landing's refusal, or its end without a verdict (it was stopped or
//! cut off), and the next attempt. Repair
//! commands report their own costs. Use the union of their lifetimes for the
//! repair time and publish only the uncovered intervals as waits.

use std::sync::Arc;

use ignite_core::ids::{Handle, MachineId, SessionId, TicketId, TreeId};
use ignite_core::protocol::Class;
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::Record;
use ignite_core::time::Timestamp;
use ignite_core::traits::{Error, Result};
use ignite_store::local::handles;
use rusqlite::TransactionBehavior;
use serde::Serialize;

use super::Records;
use crate::cache::ResultCache;

#[derive(Clone)]
pub(super) struct RetryRecords {
    pub(super) cache: Arc<ResultCache>,
    pub(super) ignite: String,
}

#[derive(Debug, Serialize)]
struct Command {
    handle: String,
    verb: String,
    started: Timestamp,
    at: Timestamp,
}

#[derive(Debug, Serialize)]
pub(crate) struct RetryGap {
    pub from: Timestamp,
    pub to: Timestamp,
    pub repair_s: f64,
    pub unattributed_s: f64,
    commands: Vec<Command>,
}

impl RetryGap {
    /// Walk commands in start order. The cursor skips all covered time, even
    /// when one command began while another was still running.
    fn between(
        from: Timestamp,
        to: Timestamp,
        commands: Vec<Command>,
    ) -> (Self, Vec<(Timestamp, Timestamp)>) {
        let mut cursor = from;
        let mut waits = Vec::new();
        for command in &commands {
            if command.started > cursor {
                waits.push((cursor, command.started));
            }
            cursor = cursor.max(command.at);
        }
        if to > cursor {
            waits.push((cursor, to));
        }
        let unattributed_s: f64 = waits
            .iter()
            .map(|(start, end)| end.seconds_since(*start))
            .sum();
        let gap = Self {
            from,
            to,
            repair_s: (to.seconds_since(from) - unattributed_s).max(0.0),
            unattributed_s,
            commands,
        };
        (gap, waits)
    }
}

impl Records {
    pub(crate) fn with_retry_records(mut self, cache: Arc<ResultCache>, ignite: String) -> Self {
        self.retry = Some(RetryRecords { cache, ignite });
        self
    }

    pub(crate) fn retry_gap(
        &self,
        machine: &MachineId,
        ticket: &TicketId,
        prior: &Handle,
        next: &Handle,
    ) -> Option<RetryGap> {
        self.retry
            .as_ref()?
            .measure(machine, ticket, prior, next)
            .unwrap_or_else(|error| {
                eprintln!(
                    "ignite: cannot account for the interval from {prior} to {next}: {error}"
                );
                None
            })
    }
}

impl RetryRecords {
    fn measure(
        &self,
        machine: &MachineId,
        ticket: &TicketId,
        prior: &Handle,
        next: &Handle,
    ) -> ignite_store::Result<Option<RetryGap>> {
        let mut conn = self.cache.conn();
        let (Some(refused), Some(retry)) = (
            handles::get(&conn, prior.as_str())?,
            handles::get(&conn, next.as_str())?,
        ) else {
            return Ok(None);
        };
        if refused.verb != "land"
            || retry.verb != "land"
            || refused.state == "running"
            || refused.exit == Some(Exit::Success as i64)
            || (refused.session, refused.tree) != (retry.session.clone(), retry.tree.clone())
        {
            return Ok(None);
        }
        let ended = if refused.state == "done"
            && matches!(refused.exit, Some(code) if code == Exit::CheckFailed as i64 || code == Exit::Conflict as i64)
        {
            "was refused"
        } else {
            "ended without a verdict"
        };
        let (Some(session), Some(tree), Some(finished)) =
            (retry.session, retry.tree, refused.finished_at)
        else {
            return Ok(None);
        };
        let (Ok(session), Ok(tree)) = (SessionId::new(session), TreeId::new(tree)) else {
            return Ok(None);
        };
        let (Ok(from), Ok(to)) = (
            Timestamp::parse(&finished),
            Timestamp::parse(&retry.started_at),
        ) else {
            return Ok(None);
        };
        if to < from {
            return Ok(None);
        }
        let commands: Vec<_> = handles::repair_commands(
            &conn,
            session.as_str(),
            tree.as_str(),
            &finished,
            &retry.started_at,
        )?
        .into_iter()
        .filter_map(|command| {
            let started = Timestamp::parse(&command.started).ok()?.max(from);
            let at = match command.finished {
                Some(end) => Timestamp::parse(&end).ok()?.min(to),
                None => to,
            };
            (at > started).then_some(Command {
                handle: command.id,
                verb: command.verb,
                started,
                at,
            })
        })
        .collect();

        let (gap, waits) = RetryGap::between(from, to, commands);
        if !waits.is_empty() {
            let queue = || -> Result<()> {
                let tx = conn
                    .transaction_with_behavior(TransactionBehavior::Immediate)
                    .map_err(|error| Error::Io(error.to_string()))?;
                if handles::mark_retry_waits(&tx, next.as_str())
                    .map_err(|error| Error::Io(error.to_string()))?
                {
                    let waiting_for =
                        format!("unattributed time after {prior} {ended}, before {next}");
                    for (started, at) in waits {
                        let record = Record {
                            ticket: Some(ticket.clone()),
                            session: Some(session.clone()),
                            tree: Some(tree.clone()),
                            family: Some("land:retry-wait".to_owned()),
                            wall_s: at.seconds_since(started),
                            waiting_for: Some(waiting_for.clone()),
                            ..Record::timing(machine.clone(), Class::Land, at, self.ignite.clone())
                        };
                        crate::outbox::push_record(&tx, &record, to)?;
                    }
                }
                tx.commit().map_err(|error| Error::Io(error.to_string()))
            };
            if let Err(error) = queue() {
                eprintln!("ignite: cannot queue retry waits for {next}: {error}");
            }
        }
        Ok(Some(gap))
    }
}
