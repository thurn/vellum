//! What one search for a past peer's open room may try, and how to abandon it.

use std::sync::Arc;

use tokio::sync::watch;

/// How [`Endpoints::probe`](crate::Endpoints::probe) looks for one peer.
#[derive(Clone, Debug)]
pub struct Search {
    /// The index in [`RELAYS`](crate::RELAYS) of the relay that last reached the peer, which is
    /// tried first.
    pub preferred_relay: Option<u8>,
    /// Whether the other relays are tried, in parallel, when the preferred one does not reach
    /// the peer.
    pub other_relays: bool,
    /// Abandons the search.
    pub cancel: Cancel,
}

/// A request to abandon the searches that share it. Clones share the request, and once made it
/// stands.
#[derive(Clone, Debug)]
pub struct Cancel(Arc<watch::Sender<bool>>);

impl Default for Cancel {
    fn default() -> Self {
        Self(Arc::new(watch::channel(false).0))
    }
}

impl Cancel {
    /// Abandon every search that shares this request, those in flight and those still to start.
    pub fn cancel(&self) {
        self.0.send_replace(true);
    }

    /// Whether [`Cancel::cancel`] was called.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        *self.0.borrow()
    }

    /// Returns once [`Cancel::cancel`] has been called.
    pub async fn cancelled(&self) {
        // This value holds the sender, so the wait can't fail.
        let _ = self.0.subscribe().wait_for(|cancelled| *cancelled).await;
    }
}
