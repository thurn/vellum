//! The engine's slow reference implementations, checked at the positions scenarios reach.

use std::cell::RefCell;
use std::collections::HashSet;

use vellum_engine::{GameTable, Layout, State, position_key};

/// The most positions [`checking_positions_once`] remembers, about 20 MB of them. It then
/// forgets them all, and checks again those it meets again.
const MOST_REMEMBERED: usize = 1 << 20;

thread_local! {
    /// The keys of the positions this thread has checked, inside [`checking_positions_once`].
    static CHECKED: RefCell<Option<HashSet<u64>>> = const { RefCell::new(None) };
}

/// Runs `body`, in which this thread checks each distinct position against the references once
/// ([`check_references`]). The scenarios generated for one card share their openings, each is
/// played again in each slot order, and a search from its end plays it once more, so nearly half
/// the positions they reach are ones already checked, and the check costs several times what the
/// play does.
pub fn checking_positions_once<R>(body: impl FnOnce() -> R) -> R {
    /// Restores what was remembered before, even when `body` panics.
    struct Restore(Option<HashSet<u64>>);
    impl Drop for Restore {
        fn drop(&mut self) {
            CHECKED.set(self.0.take());
        }
    }
    let _restore = Restore(CHECKED.replace(Some(HashSet::new())));
    body()
}

/// Checks a position against the engine's reference implementations
/// ([`vellum_engine::check_references`]), and says how they disagree. Inside
/// [`checking_positions_once`], a position that passed before passes at once.
pub fn check_references<L: Layout>(s: &State<L>, t: &GameTable) -> Result<(), String> {
    let key = CHECKED
        .with_borrow(Option::is_some)
        .then(|| position_key(s, t));
    if let Some(key) = key
        && CHECKED.with_borrow(|seen| seen.as_ref().is_some_and(|seen| seen.contains(&key)))
    {
        return Ok(());
    }
    vellum_engine::check_references(s, t)
        .map_err(|v| format!("the engine disagrees with a reference: {v:?}"))?;
    if let Some(key) = key {
        CHECKED.with_borrow_mut(|seen| {
            if let Some(seen) = seen {
                if seen.len() == MOST_REMEMBERED {
                    seen.clear();
                }
                seen.insert(key);
            }
        });
    }
    Ok(())
}
