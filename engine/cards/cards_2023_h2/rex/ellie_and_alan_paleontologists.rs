// Generated from the card store by `just card header`: notes go below the end marker.
//! Ellie and Alan, Paleontologists {2}{G}{W}{U}
//! Legendary Creature — Human Scientist, 2/5
//!
//! {T}, Exile a creature card from your graveyard: Discover X, where X is the mana value of the
//! exiled card. Activate only as a sorcery. (Exile cards from the top of your library until you
//! exile a nonland card with that mana value or less. Cast it without paying its mana cost or put
//! it into your hand. Put the rest on the bottom in a random order.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EllieAndAlanPaleontologists
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::exile(1, Zone::Graveyard, Filter::Types(Types::CREATURE)),
    ]))
    .as_a_sorcery()
    .effect(&discover(Amount::ManaValue(Objects::ExiledForThisCost)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
