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

type Span = (Timestamp, Timestamp);

struct GapSpans {
    waits: Vec<Span>,
    covered: Vec<Span>,
}

impl RetryGap {
    /// Walk commands in start order. The cursor skips all covered time, even
    /// when one command began while another was still running.
    fn between(from: Timestamp, to: Timestamp, commands: Vec<Command>) -> (Self, GapSpans) {
        let mut cursor = from;
        let mut waits = Vec::new();
        let mut covered: Vec<Span> = Vec::new();
        for command in &commands {
            if command.started > cursor {
                waits.push((cursor, command.started));
            }
            if command.at > command.started {
                if let Some(last) = covered.last_mut()
                    && command.started <= last.1
                {
                    last.1 = last.1.max(command.at);
                } else {
                    covered.push((command.started, command.at));
                }
            }
            cursor = cursor.max(command.at);
        }
        if to > cursor {
            waits.push((cursor, to));
        }
        let repair_s: f64 = covered
            .iter()
            .map(|(start, end)| end.seconds_since(*start))
            .sum();
        let unattributed_s: f64 = waits
            .iter()
            .map(|(start, end)| end.seconds_since(*start))
            .sum();
        let gap = Self {
            from,
            to,
            repair_s,
            unattributed_s,
            commands,
        };
        (gap, GapSpans { waits, covered })
    }
}

impl Records {
    pub(crate) fn with_retry_records(mut self, cache: Arc<ResultCache>, ignite: String) -> Self {
        self.retry = Some(RetryRecords { cache, ignite });
        self
    }

    /// A successful command or a different checkout starts a new landing. If
    /// the handles are unavailable, the progress file can still supply a refusal.
    pub(in crate::land) fn can_retry(&self, prior: &Handle, next: &Handle) -> bool {
        let Some(records) = &self.retry else {
            return true;
        };
        let conn = records.cache.conn();
        let Ok(Some(prior)) = handles::get(&conn, prior.as_str()) else {
            return true;
        };
        if prior.exit == Some(Exit::Success as i64) {
            return false;
        }
        let Ok(Some(next)) = handles::get(&conn, next.as_str()) else {
            return true;
        };
        same_checkout(&prior, &next)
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
            || !same_checkout(&refused, &retry)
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

        let (gap, spans) = RetryGap::between(from, to, commands);
        if !spans.waits.is_empty() || !spans.covered.is_empty() {
            let mut queue = || -> Result<()> {
                let tx = conn
                    .transaction_with_behavior(TransactionBehavior::Immediate)
                    .map_err(|error| Error::Io(error.to_string()))?;
                if handles::mark_retry_waits(&tx, next.as_str())
                    .map_err(|error| Error::Io(error.to_string()))?
                {
                    let context = RetryContext {
                        machine,
                        ticket: ticket.clone(),
                        session: session.clone(),
                        tree: tree.clone(),
                        ignite: &self.ignite,
                        queued_at: to,
                    };
                    let repair_note =
                        format!("repair commands after {prior} {ended}, before {next}");
                    push_spans(
                        &tx,
                        &context,
                        "land:retry-repair",
                        &repair_note,
                        &spans.covered,
                    )?;
                    let wait_note =
                        format!("unattributed time after {prior} {ended}, before {next}");
                    push_spans(&tx, &context, "land:retry-wait", &wait_note, &spans.waits)?;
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

fn same_checkout(
    prior: &ignite_store::local::rows::Handle,
    next: &ignite_store::local::rows::Handle,
) -> bool {
    prior.session == next.session && prior.tree == next.tree
}

struct RetryContext<'a> {
    machine: &'a MachineId,
    ticket: TicketId,
    session: SessionId,
    tree: TreeId,
    ignite: &'a str,
    queued_at: Timestamp,
}

fn push_spans(
    tx: &rusqlite::Connection,
    context: &RetryContext<'_>,
    family: &str,
    note: &str,
    spans: &[Span],
) -> Result<()> {
    for &(started, at) in spans {
        let record = Record {
            ticket: Some(context.ticket.clone()),
            session: Some(context.session.clone()),
            tree: Some(context.tree.clone()),
            family: Some(family.to_owned()),
            wall_s: at.seconds_since(started),
            waiting_for: Some(note.to_owned()),
            ..Record::timing(
                context.machine.clone(),
                Class::Land,
                at,
                context.ignite.to_owned(),
            )
        };
        crate::outbox::push_record(tx, &record, context.queued_at)?;
    }
    Ok(())
}
