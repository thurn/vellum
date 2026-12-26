//! Copying a card revealed as its controller drew it.
//!
//! Implements: none. Uses the cast during resolution in the parent module.

use super::{Bitboard, CastFace, CastTerms, Layout, Outcome, Players, Run, Stop, offer_spell};
use crate::ids::CardId;
use crate::query::Copiable;
use vellum_card::{TriggerEvent, Zone};
use vellum_kernel::UnsignedNumber as _;

/// See CR 608.2h: "if it's no longer in that zone ... the effect uses
/// the object's last known information." A revealed card in hand has
/// its printed values, even if the card now represents a different face or a copy on
/// the battlefield. Make the copy in hand (see CR 707.12), so casting it counts as
/// casting from hand. A declined copy ceases to exist (see CR 704.5e).
pub(super) fn offer<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    terms: CastTerms,
) -> Result<Option<Outcome<L>>, Stop> {
    let Some(caster) = run.one(player) else {
        return Ok(None);
    };
    let (game, resolution) = run.resolving();
    if !resolution
        .ability
        .trigger()
        .is_some_and(|tr| tr.event == TriggerEvent::RevealFirstDraw)
    {
        return Ok(None);
    }
    let Some(info) = resolution.entry.info() else {
        return Ok(Some(Outcome::NOTHING));
    };
    // While the original is still in hand, the ordinary copy offer names its
    // slot and only creates the copy when the player accepts.
    if info.object.is_some_and(|card| game.state.is_current(card)) {
        return Ok(None);
    }
    // Once the card has left, the offer must show the remembered card, never
    // the new object in that slot. Use a temporary copy as for a named card.
    let number = usize::try_from(info.amount.to_u64()).expect("a game card index fits usize");
    let values = Copiable::of_card(L::Card::from_index(number));
    let copy = game
        .state
        .copy_in_zone(game.table, game.sink, values, caster, Zone::Hand)?;
    let cards = Bitboard::single(copy);
    let cast = offer_spell(
        game,
        resolution,
        cards,
        caster,
        terms,
        None,
        false,
        CastFace::Up,
        None,
        0,
    )?;
    if cast.is_none() {
        game.state.cease_to_exist(copy)?;
        return Ok(Some(Outcome::NOTHING));
    }
    Ok(Some(Outcome::acted_on(game.state, cards)))
}
