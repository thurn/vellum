//! The cards put into a graveyard this turn, for "target creature card from a graveyard that was
//! put there this turn" ([`vellum_card::Filter::PutIntoGraveyardThisTurn`]).
//!
//! Implements: none. The kernel keeps what the rules note here.

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::state::{State, Zone};
use crate::table::GameTable;

/// Has the card in `slot`, just put into a graveyard from the zone `from`, remember it for the turn. A
/// token is no card, and ceases to exist there (see CR 111.7). Out of line: only a game with a
/// card that asks comes here.
#[cold]
#[inline(never)]
pub(super) fn note<L: Layout>(s: &mut State<L>, slot: L::Slot, from: Zone) -> Result<(), Full> {
    if s.object(slot).is_token() || s.put_into_graveyard_this_turn(slot, None) {
        return Ok(());
    }
    s.remember_put_into_graveyard(slot, from)
}

/// [`note`] for each card of the merged or melded permanents among `cards` that is in a
/// graveyard: the cards under a permanent go there with it.
#[cold]
#[inline(never)]
pub(super) fn note_pile<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    for &slot in s.in_game_order(t, cards)?.iter() {
        if s.object(slot).zone() == Zone::Graveyard {
            note(s, slot, Zone::Battlefield)?;
        }
    }
    Ok(())
}
