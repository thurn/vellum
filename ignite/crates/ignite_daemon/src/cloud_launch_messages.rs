//! The messages the cloud launcher sends to the sessions it follows: wake messages, and the
//! `ignite tell` comments written after a session claimed its ticket.

use ignite_core::cli::cloud;
use ignite_core::ids::CloudSessionId;
use ignite_core::protocol::tell::told_text;
use ignite_core::time::Timestamp;

use super::{CloudLauncher, CodexTurn, Followed, WakeOutcome};

#[derive(PartialEq)]
enum Delivery {
    Sent,
    Limited,
    Failed,
}

impl CloudLauncher {
    fn message(&self, session: &CloudSessionId, text: &str) -> Delivery {
        if session.is_codex_thread() {
            return if self.message_codex(session, text) {
                Delivery::Sent
            } else {
                Delivery::Failed
            };
        }
        let command = cloud::send_command(&self.program(), session);
        match self.cli.send(&command, text) {
            Ok(()) => Delivery::Sent,
            Err(error) if ignite_core::cli::claude::is_plan_limit_text(&error.to_string()) => {
                Delivery::Limited
            }
            Err(error) => {
                eprintln!("ignite: a message to {session} was not sent: {error}");
                Delivery::Failed
            }
        }
    }

    /// Sends the silent `session` its wake message, and saves when it was sent.
    ///
    /// A running Codex turn that refuses the message counts as woken: that starts the 30
    /// minutes after which its silence gives the ticket back. Otherwise a turn that hangs would
    /// keep its ticket until it ends.
    pub(super) fn wake(&self, session: &Followed, turn: Option<&CodexTurn>, now: Timestamp) {
        let ticket = session.ticket.as_str();
        let text = if session.session.is_codex_thread() {
            cloud::codex_wake_text(ticket)
        } else {
            cloud::wake_text(ticket)
        };
        let running = matches!(turn, Some(CodexTurn::Running { .. }));
        // A quota refusal cannot wake the worker. Allow the same grace period for
        // attached commands to report progress. Retry ordinary delivery failures.
        let outcome = match self.message(&session.session, &text) {
            Delivery::Sent => WakeOutcome::Delivered,
            Delivery::Limited => WakeOutcome::Limited,
            Delivery::Failed if running => WakeOutcome::Running,
            Delivery::Failed => return,
        };
        self.change(session, |s| {
            s.woken_at = Some(now);
            s.wake_outcome = Some(outcome);
        });
    }

    /// Sends the ticket's latest `ignite tell` to its session, once, when it was written after
    /// the session claimed the ticket, worded as a CLI worker receives it.
    pub(super) fn deliver_tell(&self, session: &Followed, claimed_at: Timestamp) {
        let detail = match self.hub.ticket(&session.ticket) {
            Ok(detail) => detail,
            Err(error) => {
                return eprintln!("ignite: {} was not read for tells: {error}", session.ticket);
            }
        };
        let metadata = &detail.ticket.metadata;
        let Some(tell) = metadata.get("tell").and_then(serde_json::Value::as_u64) else {
            return;
        };
        if tell <= session.tell {
            return;
        }
        let comment = detail
            .comments
            .iter()
            .flatten()
            .find(|comment| u64::from(comment.n) == tell && comment.at >= claimed_at);
        if let Some(comment) = comment {
            let urgent = metadata
                .get(crate::dispatchd::TELL_NOW_KEY)
                .and_then(serde_json::Value::as_u64)
                == Some(tell);
            let text = told_text(&session.ticket, tell, &comment.text, urgent);
            if self.message(&session.session, &cloud::message_text(&text)) != Delivery::Sent {
                return;
            }
        }
        self.change(session, |s| s.tell = tell);
    }
}
