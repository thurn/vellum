//! Sacrificing one permanent while a card returns in its place
//! ([`vellum_card::Effect::SacrificeAndReturn`]).
//!
//! Implements: none. It composes the sacrifice and the move onto the battlefield.

use vellum_card::Objects;

use crate::actions::discard::caused_by;
use crate::bitboard::Bitboard;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::Zone;
use crate::zones;

/// The controller of the permanent `sacrifice` names sacrifices it and returns the card
/// `give_back` names to the battlefield, with nothing asked between the two, so that no player
/// gets priority in between. A permanent that has left, or a card that is no longer in a
/// graveyard, leaves both where they are. A permanent that can't be sacrificed stays and the
/// card still returns, since an effect does as much as it can (see CR 609.3). The outcome is
/// the card returned.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    sacrifice: Objects,
    give_back: Objects,
) -> Result<Outcome<L>, crate::fixed::Full> {
    let Some(slot) = crate::zones::tokens::stack::sole_permanent(run, sacrifice) else {
        return Ok(Outcome::NOTHING);
    };
    let Some(card) = run
        .state()
        .each_token(run.scene().objects(give_back))
        .sole()
    else {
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
    // What a sacrifice instruction could take: not what can't be sacrificed, nor what this
    // player's effect can't make its controller sacrifice.
    let able = !super::sacrifice::able(run, run.permanents(sacrifice)).is_empty();
    let you = run.you();
    let (game, _) = run.resolving();
    if able {
        caused_by(game, you, |game| {
            super::sacrifice::sacrifice(game, permanent)
        })?;
    }
    zones::put_onto_battlefield_by(game, player, Bitboard::single(card))?;
    Ok(Outcome::acted_on(run.state(), Bitboard::single(card)))
}
