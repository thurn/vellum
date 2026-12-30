//! How many cards a player scries once the effects that add to the number have applied.
//!
//! Implements: none. Rule 614 belongs to `replacement`, and scrying to `actions::scry`.

use vellum_card::{Replaced, Replacement, Rewrite};

use super::changed;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::ReplacementKind;

/// How many cards `player` scries where an instruction has them scry `n`, which is not zero
/// ([`Replacement::scries_plus`]). Each effect applies once (see [CR 614.5]): "A replacement
/// effect doesn’t invoke itself repeatedly; it gets only one opportunity to affect an event or
/// any modified events that may replace that event." All of them add, so their order changes
/// nothing and nobody is asked. One AND in a game with no such card.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[inline]
pub(crate) fn scry_count<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    n: u32,
) -> Result<u32, Full> {
    if !(game.table.replaces_any()).replaces(ReplacementKind::Scry) {
        return Ok(n);
    }
    let pick = |r: &Replacement| match *r {
        Replacement {
            replaces: Replaced::Scry(players),
            rewrite: Rewrite::Plus(more),
        } => Some((players, more)),
        _ => None,
    };
    changed(game, player, ReplacementKind::Scry, pick, n, |n, more| {
        n.checked_add(more.into())
    })
}
