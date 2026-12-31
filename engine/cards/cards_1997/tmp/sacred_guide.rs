// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacred Guide {W}
//! Creature — Human Cleric, 1/1
//!
//! {1}{W}, Sacrifice this creature: Reveal cards from the top of your library until you reveal a
//! white card. Put that card into your hand and exile all other cards revealed this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SacredGuide
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::SACRIFICE])).effect(
            &reveal_until_then(
                you(),
                Filter::Colors(Colors::WHITE),
                &Revealed::new(PutTo::Hand { reveal: false }, LibraryRest::Exile),
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
