//! Cloneable handle to a running [`super::ConsoleService`] for submitting commands and
//! completion requests from threads outside the frame thread.

use std::sync::mpsc::{Sender, channel};

use vellum_console::{Completions, Reply};

use super::ServiceWork;
use crate::session::SharedSessions;

/// Cloneable handle to a running [`super::ConsoleService`], for submitting commands and completion
/// requests from threads outside the frame thread (such as the console socket listener).
#[derive(Clone)]
pub struct ConsoleHandle {
    pub(super) sessions: SharedSessions,
    pub(super) sender: Sender<ServiceWork>,
}

impl ConsoleHandle {
    /// Enables [`vellum_session::InspectSnapshot`] publishing on the attached [`Sessions`],
    /// if one is present.
    pub(super) fn enable_inspect(&self) {
        if let Some(s) = self.sessions.get() {
            s.enable_inspect();
        }
    }

    /// Runs `line` on the console service thread and waits for its [`Reply`].
    #[must_use]
    pub fn run(&self, line: &str) -> Reply {
        self.enable_inspect();
        let (tx, rx) = channel();
        if self
            .sender
            .send(ServiceWork::Line(line.to_owned(), tx))
            .is_err()
        {
            return Reply::err("console service thread stopped");
        }
        rx.recv()
            .unwrap_or_else(|_| Reply::err("console service thread stopped"))
    }

    /// Computes grammar and game-state completions for `line` at byte offset `cursor`.
    #[must_use]
    pub fn complete(&self, line: &str, cursor: usize) -> Completions {
        self.enable_inspect();
        let clamped = clamp_char_boundary(line, cursor);
        let (tx, rx) = channel();
        if self
            .sender
            .send(ServiceWork::Complete(line.to_owned(), clamped, tx))
            .is_err()
        {
            return Completions::empty(clamped);
        }
        rx.recv().unwrap_or_else(|_| Completions::empty(clamped))
    }
}

/// Clamps byte offset `cursor` to `<= line.len()` on a valid UTF-8 character boundary.
pub(super) fn clamp_char_boundary(line: &str, cursor: usize) -> usize {
    let mut pos = cursor.min(line.len());
    while pos > 0 && !line.is_char_boundary(pos) {
        pos -= 1;
    }
    pos
}
