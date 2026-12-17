//! Games between several players' apps: the guest's session ([`guest`]), which plays a game
//! another player's app hosts.

pub mod guest;

use app_client::command::{Reply, SessionCommand, SessionError};
use vellum_host::Inbox;

pub use guest::{Dial, Guest, Last, Remote, Timing};

use crate::session::{Live, Session};

/// The game `Live` has joined as a guest, if any, and how it makes a guest when asked to
/// join one.
#[derive(Default)]
pub(crate) struct Joining {
    make: Option<Box<dyn FnMut() -> Guest>>,
    remote: Option<Remote>,
}

impl Joining {
    /// The reply to `command` when it joins a game or is for the game joined, or `None` for
    /// the local session to answer it.
    pub(crate) fn run(&mut self, inbox: &Inbox, command: &SessionCommand) -> Option<Reply> {
        if let SessionCommand::Join(_) = command {
            let Some(make) = &mut self.make else {
                return Some(Reply::Done(Err(SessionError::Disconnected)));
            };
            let remote = self.remote.insert(Remote::new(make(), inbox.clone()));
            return Some(remote.run(command.clone()));
        }
        match &mut self.remote {
            Some(remote) if remote.is_joined() => Some(remote.run(command.clone())),
            _ => None,
        }
    }

    pub(crate) fn end(&mut self) {
        if let Some(mut remote) = self.remote.take() {
            remote.end();
        }
    }
}

impl Live {
    /// The same session, which joins another player's game on `SessionCommand::Join` as the
    /// guest `make` builds, and from then on sends the commands of the guest's seat to that
    /// game's host in place of answering them.
    #[must_use]
    pub fn joining_as(mut self, make: impl FnMut() -> Guest + 'static) -> Self {
        self.joining.make = Some(Box::new(make));
        self
    }
}
