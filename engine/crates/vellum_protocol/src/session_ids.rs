use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::SessionId;

/// Sessions that emit to the same stage share one sequence.
#[derive(Clone, Default)]
pub struct SessionIds(Arc<AtomicU32>);

impl SessionIds {
    /// Keep later deals above the game restored from a match checkpoint.
    pub fn reserve_through(&self, game: SessionId) {
        self.0.fetch_max(game.0, Ordering::Relaxed);
    }

    pub fn allocate(&self) -> SessionId {
        let previous = self
            .0
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |last| {
                last.checked_add(1)
            })
            .expect("session numbers exhausted");
        SessionId(previous + 1)
    }
}
