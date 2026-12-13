//! A player a permanent chooses as it enters ([`vellum_card::Rewrite::Choose`] of
//! [`ChosenKind::Player`] or [`ChosenKind::Opponent`]), as Stuffy Doll's "As this creature
//! enters, choose a player." and Nyxathid's "choose an opponent." The choice is one pick among
//! the players offered ([`catalog::player_decision`]), made before the permanent enters (see
//! CR 614.12a). In a two-player game an opponent is the one player offered, so nobody is asked.
//!
//! Implements: none. Asks the choice the parent module's rule makes.

use vellum_card::ChosenKind;
use vellum_kernel::chosen::ChosenValue;

use super::super::answer;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::catalog;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;

/// The player of `kind` that `chooser` chooses for the permanent in `slot` as it enters,
/// asked through the record of answers, or `None` where no player can be chosen.
///
/// Out of line: only a game with a card that chooses a player comes here.
#[cold]
#[inline(never)]
pub(super) fn player<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
    chooser: Seat,
    kind: ChosenKind,
) -> Result<Option<ChosenValue<L>>, Full> {
    let Some(d) = catalog::player_decision(s, chooser, kind, Bitboard::single(slot))? else {
        return Ok(None);
    };
    let chosen = d.candidates.option(answer(s, sink, &d)?);
    Ok(Some(catalog::player_value(chosen)))
}
