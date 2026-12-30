//! Sacrificing one permanent while a card returns in its place
//! ([`vellum_card::Effect::SacrificeAndReturn`]).
//!
//! Implements: none. It sacrifices as [`super::sacrifice`] does and returns the card as
//! [`crate::zones`] puts cards onto the battlefield.

use vellum_card::Objects;

use crate::actions::discard::caused_by;
use crate::bitboard::Bitboard;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::Zone;
use crate::zones;

/// The controller of the permanent `sacrifice` names sacrifices it and returns the card
/// `give_back` names to the battlefield, with nothing asked between the two, so that no player
/// gets priority and nothing is done in between. It is all or nothing: a permanent that has left
/// or can't be sacrificed, or a card that is no longer in a graveyard, leaves both where they
/// are. The outcome is the card returned.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    sacrifice: Objects,
    give_back: Objects,
) -> Result<Outcome<L>, crate::fixed::Full> {
    // What a sacrifice instruction could take: not what can't be sacrificed, nor what this
    // player's effect can't make its controller sacrifice.
    let named = run.permanents(sacrifice);
    let Some(slot) = super::sacrifice::able(run, named).sole() else {
        return Ok(Outcome::NOTHING);
    };
    let Some(card) = run.scene().objects(give_back).sole() else {
        return Ok(Outcome::NOTHING);
    };
    let state = run.state();
    let Some(permanent) = state.permanent_at(slot) else {
        return Ok(Outcome::NOTHING);
    };
    if state.object(card).zone() != Zone::Graveyard {
        return Ok(Outcome::NOTHING);
    }
    let player = state.controller(slot);
    let you = run.you();
    let (game, _) = run.resolving();
    caused_by(game, you, |game| super::sacrifice::sacrifice(game, permanent))?;
    zones::put_onto_battlefield_by(game, player, Bitboard::single(card))?;
    Ok(Outcome::acted_on(run.state(), Bitboard::single(card)))
}
