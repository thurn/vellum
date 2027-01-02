//! Copying the ability's source card when it has already left the zone it was in
//! (see [CR 608.2h], see [CR 707.12]).
//!
//! Implements: none. Uses the cast during resolution in the parent module (see CR 608.2h, CR 707.12).
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
//! [CR 707.12]: https://yawgatog.com/resources/magic-rules/#R70712

use vellum_card::{CastFace, CastSubstitute, CastTerms, Zone};

use super::{Bitboard, Layout, Outcome, Run, Seat, Stop, kind, offer_spell};
use crate::query::Copiable;

/// Creates a copy of the ability's departed source card from its last known information in the
/// zone the ability functioned in (see CR 608.2h, see CR 707.12) and offers to cast it. A
/// declined or uncastable copy ceases to exist (see CR 704.5e).
#[allow(clippy::too_many_arguments)]
pub(super) fn offer<L: Layout>(
    run: &mut Run<'_, '_, L>,
    caster: Seat,
    terms: CastTerms,
    below: Option<i64>,
    face: CastFace,
    within_x: bool,
    instead: Option<CastSubstitute>,
    shared: u64,
) -> Result<Outcome<L>, Stop> {
    let Some(source) = run.resolution().entry.source() else {
        return Ok(Outcome::NOTHING);
    };
    let values = run.scene().departed_source_copiable().map_or_else(
        || {
            let object = run.state().object(source.slot);
            let card = if !object.is_token() && object.zone() != Zone::Nowhere {
                run.state().definition(source.slot).record(run.scene().t).0
            } else {
                run.resolution().entry.card()
            };
            Copiable::of_card(card)
        },
        |values| values.without_full_text(run.scene().t),
    );
    let (game, resolution) = run.resolving();
    let zone = resolution
        .ability
        .zones()
        .iter()
        .next()
        .unwrap_or(Zone::Battlefield);
    let copy = game
        .state
        .copy_in_zone(game.table, game.sink, values, caster, zone)?;
    let mut cards = Bitboard::single(copy);
    if within_x {
        cards = kind::within_spent(game.state, game.table, cards, resolution.entry.spent_on_x());
    }
    let cast = if cards.is_empty() {
        None
    } else {
        offer_spell(
            game, resolution, cards, caster, terms, below, false, face, instead, shared,
        )?
    };
    if cast.is_none() {
        game.state.cease_to_exist(copy)?;
        return Ok(Outcome::NOTHING);
    }
    Ok(Outcome::acted_on(game.state, cards))
}
