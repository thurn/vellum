//! Pays a cost's mill ([`crate::card::CostPart::Mill`]): the top cards of the payer's library
//! put into their graveyard, after every other part of the cost.
//!
//! Implements: none. Pays a mill cost last, as the parent module's payment order says.

use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

use super::super::steps::top;

/// Whether `player` can mill `n` cards to pay a cost (see [CR 701.17b]): "the player can't pay
/// a cost that includes milling a number of cards greater than the number of cards in their
/// library."
///
/// [CR 701.17b]: https://yawgatog.com/resources/magic-rules/#R70117b
#[inline]
pub(crate) fn can_mill<L: Layout>(s: &State<L>, player: Seat, n: u8) -> bool {
    s.library(player).len() >= usize::from(n)
}

/// Mills the cards the cost of the ability on top of the stack says, once every other part of
/// it is paid (see [CR 601.2h]): "First, they pay all costs that don't involve random elements or
/// moving objects from the library to a public zone, in any order. Then they pay all remaining
/// costs in any order." The mill goes through the effect's own, so what triggers on milled
/// cards sees it.
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
pub(super) fn pay_last<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let entry = top(s);
    let Some(n) = entry.ability_in(t).and_then(|a| a.cost().mills()) else {
        return Ok(());
    };
    let player = entry.controller();
    crate::actions::mill::mill(&mut Game::new(s, t, sink), player, L::Count::from(n))?;
    Ok(())
}
