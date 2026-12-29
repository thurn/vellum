//! Offering a free cast of a copy in exile for paradigm's recurring delayed trigger
//! (see [CR 702.192a], see [CR 707.12]).
//!
//! Implements: none. Uses the cast during resolution in the parent module (see CR 702.192a, CR 707.12).
//!
//! [CR 702.192a]: https://yawgatog.com/resources/magic-rules/#R702192a
//! [CR 707.12]: https://yawgatog.com/resources/magic-rules/#R70712

use vellum_card::{CastFace, CastTerms, Players, Zone};
use vellum_kernel::UnsignedNumber as _;

use super::{Bitboard, Layout, Outcome, Run, Stop, offer_spell};

/// Creates a fresh copy in exile from the copiable characteristics recorded when the paradigm
/// spell first resolved for its controller, and offers to cast it without paying its mana cost
/// via `Purpose::CastOffer`. Declining or being unable to cast lets the copy cease to exist
/// without disturbing the recurring delayed trigger for future turns.
pub(super) fn offer<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    terms: CastTerms,
) -> Result<Option<Outcome<L>>, Stop> {
    let Some(caster) = run.one(player) else {
        return Ok(None);
    };
    let (game, resolution) = run.resolving();
    if !resolution.ability.is_paradigm() {
        return Ok(None);
    }
    let Some(info) = resolution.entry.info() else {
        return Ok(Some(Outcome::NOTHING));
    };
    let ordinal = usize::try_from(info.amount.to_u64()).expect("paradigm ordinal fits usize");
    let Some(values) = game.state.resolved_spell(caster, ordinal) else {
        return Ok(Some(Outcome::NOTHING));
    };
    // see CR 707.12: the copy is created in exile and then cast while the delayed ability resolves.
    let copy = game
        .state
        .copy_in_zone(game.table, game.sink, values, caster, Zone::Exile)?;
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
