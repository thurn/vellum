//! The cards put into a graveyard this turn, for "target creature card from a graveyard that was
//! put there this turn" ([`vellum_card::Filter::PutIntoGraveyardThisTurn`]), and this combat, for
//! one "that wasn't put there this combat" ([`vellum_card::Filter::PutIntoGraveyardThisCombat`]).
//!
//! Implements: none. The kernel keeps what the rules note here.

use vellum_card::TurnPhase;

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::state::{State, Zone};
use crate::table::{Capability, GameTable};

/// Whether a card of the game asks which cards were put into a graveyard this turn or this combat.
#[inline]
pub(super) fn asks(t: &GameTable) -> bool {
    t.can_either(
        Capability::ReadsGraveyardArrivals,
        Capability::ReadsCombatArrivals,
    )
}

/// Has the card in `slot`, just put into a graveyard from the zone `from`, remember it for the
/// turn, and in the combat phase for that phase, whichever a card of the game asks. A token is no
/// card, and ceases to exist there (see CR 111.7). Out of line: only a game with a card that asks
/// comes here.
#[cold]
#[inline(never)]
pub(super) fn note<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    from: Zone,
) -> Result<(), Full> {
    if s.object(slot).is_token() {
        return Ok(());
    }
    if t.can(Capability::ReadsGraveyardArrivals) && !s.put_into_graveyard_this_turn(slot, None) {
        s.remember_put_into_graveyard(slot, from)?;
    }
    if t.can(Capability::ReadsCombatArrivals)
        && TurnPhase::of(s.turn().step()) == TurnPhase::Combat
        && !s.put_into_graveyard_this_combat(slot)
    {
        s.remember_put_into_graveyard_in_combat(slot)?;
    }
    Ok(())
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
            note(s, t, slot, Zone::Battlefield)?;
        }
    }
    Ok(())
}
