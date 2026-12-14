//! Batched discard triggers ([`crate::card::TriggerEvent::Discards`] with `batched`):
//! "Whenever you discard one or more cards". Raised once per discarding player per
//! instruction, cost payment or cleanup step, after the cards have moved and the per-card
//! discard events have settled.
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use super::match_kind;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::MatchedEvent;
use crate::state::State;
use crate::table::GameTable;
use vellum_kernel::Number as _;

/// Matches `player` discarding `count` cards as one batch against the batched discard
/// triggers of the game. Callers test first that a card of the game listens for batched
/// discards (`EventKind::DiscardBatch`) and that `count > 0`, so a game without one pays
/// that test alone.
#[cold]
#[inline(never)]
pub(crate) fn discard_batch<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    count: u32,
) -> Result<(), Full> {
    if count == 0 {
        return Ok(());
    }
    let count = L::Count::try_from_u64(u64::from(count)).ok_or(Full::here())?;
    match_kind(s, t, &MatchedEvent::DiscardBatch { player, count })
}
