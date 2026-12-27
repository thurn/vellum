//! The kinds of source that a card with prowl asks about: those with a creature type it prints.
//!
//! Implements: none. Finds the state a game's cards read.

use vellum_card::{CardDef, Condition, CostKeyword, Filter, Types, Words};

/// The filter of each creature type printed on a face of `def` that has a cost whose condition is
/// [`Condition::DealtCombatDamageWithTypeOfThis`]. The condition names no filter, so walking it
/// finds none.
///
/// These are the only types such a card can be asked about, unless an effect gives its spell a
/// creature type that no card with prowl in the game prints, or gives prowl to a spell that prints
/// such a type. Combat damage dealt by a source of that type is not noted.
pub(super) fn asked_by(def: &CardDef) -> impl Iterator<Item = &'static Filter> + '_ {
    let asks = |face: &&vellum_card::Face| {
        (face.casting.iter())
            .filter_map(|option| option.cost_keyword().and_then(CostKeyword::condition))
            .any(|condition| *condition == Condition::DealtCombatDamageWithTypeOfThis)
    };
    (def.faces.iter())
        .filter(asks)
        .flat_map(|face| face.subtypes.read(&Words::NONE).iter())
        .filter(|subtype| subtype.card_type().intersects(Types::CREATURE))
        .map(vellum_card::Subtype::filter)
}
