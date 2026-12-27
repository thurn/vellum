//! The engine's slow reference implementations, checked at the positions scenarios reach.

use std::cell::RefCell;
use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use vellum_engine::{GameTable, Layout, State, position_key};

/// The most positions a [`CheckedPositions`] remembers, about 20 MB of them. It then
/// forgets them all, and checks again those it meets again.
const MOST_REMEMBERED: usize = 1 << 20;

/// The positions that passed the reference checks ([`check_references`]), by their keys. The
/// threads that share one card's scenarios can share it.
#[derive(Clone, Default)]
pub struct CheckedPositions(Arc<Mutex<HashSet<u64>>>);

impl CheckedPositions {
    /// Runs `body`, in which this thread checks each position that is not among these against
    /// the references, and adds it to them. The scenarios generated for one card share their
    /// openings, the generator plays each of them before the card's check does, and each is
    /// played again in each slot order, so many of the positions they reach are ones already
    /// checked, and the check costs several times what the play does.
    pub fn sharing<R>(&self, body: impl FnOnce() -> R) -> R {
        /// Restores what was remembered before, even when `body` panics.
        struct Restore(Option<CheckedPositions>);
        impl Drop for Restore {
            fn drop(&mut self) {
                CHECKED.set(self.0.take());
            }
        }
        let _restore = Restore(CHECKED.replace(Some(self.clone())));
        body()
    }

    /// No thread panics while it holds the lock.
    fn keys(&self) -> MutexGuard<'_, HashSet<u64>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn contains(&self, key: u64) -> bool {
        self.keys().contains(&key)
    }

    fn insert(&self, key: u64) {
        let mut keys = self.keys();
        if keys.len() == MOST_REMEMBERED {
            keys.clear();
        }
        keys.insert(key);
    }
}

thread_local! {
    /// The positions this thread need not check again, inside [`CheckedPositions::sharing`].
    static CHECKED: RefCell<Option<CheckedPositions>> = const { RefCell::new(None) };
}

/// Runs `body`, in which this thread checks each distinct position against the references once
/// ([`CheckedPositions::sharing`]).
pub fn checking_positions_once<R>(body: impl FnOnce() -> R) -> R {
    CheckedPositions::default().sharing(body)
}

/// Checks a position against the engine's reference implementations
/// ([`vellum_engine::check_references`]), and says how they disagree. Inside
/// [`CheckedPositions::sharing`], a position that passed before passes at once.
pub fn check_references<L: Layout>(s: &State<L>, t: &GameTable) -> Result<(), String> {
    let known = CHECKED.with_borrow(Clone::clone);
    let known = known.map(|checked| (checked, position_key(s, t)));
    if let Some((checked, key)) = &known
        && checked.contains(*key)
    {
        return Ok(());
    }
    vellum_engine::check_references(s, t)
        .map_err(|v| format!("the engine disagrees with a reference: {v:?}"))?;
    if let Some((checked, key)) = known {
        checked.insert(key);
    }
    Ok(())
}
