//! [`SharedSessions`]: what the console service sees of the session thread's session.

use std::sync::{Arc, Mutex, PoisonError};

use vellum_session::Sessions;

use super::Session;
use crate::multiplayer::JoinedWatch;

/// Handle to the session thread's current [`Sessions`], updated whenever the session thread
/// builds or rebuilds its [`Live`] session, and to whether that session is joined to a game
/// another player's app hosts.
#[derive(Clone, Default)]
pub struct SharedSessions(Arc<Mutex<Attached>>);

#[derive(Clone, Default)]
struct Attached {
    sessions: Option<Arc<Sessions>>,
    joined: Option<JoinedWatch>,
}

impl SharedSessions {
    /// Creates a handle pre-populated with `sessions`.
    #[must_use]
    pub fn new(sessions: Arc<Sessions>) -> Self {
        Self(Arc::new(Mutex::new(Attached {
            sessions: Some(sessions),
            joined: None,
        })))
    }

    /// Returns a clone of the current [`Sessions`] handle, if any.
    #[must_use]
    pub fn get(&self) -> Option<Arc<Sessions>> {
        self.lock().sessions.clone()
    }

    /// Whether the session is joined to a game another player's app hosts, whose commands go
    /// to that app rather than to these sessions.
    #[must_use]
    pub fn is_joined(&self) -> bool {
        (self.lock().joined.as_ref()).is_some_and(JoinedWatch::is_joined)
    }

    /// Attaches `session`'s sessions and joined state, or with `None` detaches them.
    pub(crate) fn attach(&self, session: Option<&impl Session>) {
        *self.lock() = Attached {
            sessions: session.and_then(Session::sessions),
            joined: session.and_then(Session::joined),
        };
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Attached> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl super::Live {
    /// A handle the console service reads this session through, as the session thread gives
    /// it for the session it runs.
    #[must_use]
    pub fn console_sessions(&self) -> SharedSessions {
        let shared = SharedSessions::default();
        shared.attach(Some(self));
        shared
    }
}
