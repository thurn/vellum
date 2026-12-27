//! "Each player loses all unspent mana" ([`vellum_card::PlayersEffect::LoseUnspentMana`]).
//!
//! Implements: none. The kernel empties the pool (see CR 106.4).

use vellum_card::Players;

use crate::interpret::{Outcome, Run};
use crate::layout::Layout;

/// Empties the mana pool of each of `players`. No step or phase ends, so what keeps mana as those
/// end keeps none of it. The outcome of the instruction before is kept.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>, players: Players) -> Outcome<L> {
    for player in run.in_turn_order(players) {
        run.game().state.lose_unspent_mana(player);
    }
    run.outcome()
}
