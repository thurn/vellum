//! The messages the cloud launcher sends to the sessions it follows: wake messages, and the
//! `ignite tell` comments written after a session claimed its ticket.

use ignite_core::cli::cloud;
use ignite_core::ids::CloudSessionId;
use ignite_core::protocol::tell::told_text;
use ignite_core::time::Timestamp;

use super::{CloudLauncher, Followed};

impl CloudLauncher {
    /// Sends `text` to `session`. Returns whether it was sent.
    pub(super) fn message(&self, session: &CloudSessionId, text: &str) -> bool {
        if session.is_codex_thread() {
            return self.message_codex(session, text);
        }
        let command = cloud::send_command(&self.program(), session);
        match self.cli.send(&command, text) {
            Ok(()) => true,
            Err(error) => {
                eprintln!("ignite: a message to {session} was not sent: {error}");
                false
            }
        }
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
            if !self.message(&session.session, &cloud::message_text(&text)) {
                return;
            }
        }
        self.change(session, |s| s.tell = tell);
    }
}
