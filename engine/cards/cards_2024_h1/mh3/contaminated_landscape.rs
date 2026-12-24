// Generated from the card store by `just card header`: notes go below the end marker.
//! Contaminated Landscape
//! Land
//!
//! {T}: Add {C}.
//! {T}, Sacrifice this land: Search your library for a basic Plains, Island, or Swamp card, put it
//! onto the battlefield tapped, then shuffle.
//! Cycling {W}{U}{B} ({W}{U}{B}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ContaminatedLandscape
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(tap_and_sacrifice()).effect(&search(
            you(),
            Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Subtype(Subtype::Island),
                    Filter::Subtype(Subtype::Swamp),
                ]),
            ]),
            Found::OntoBattlefieldTapped,
        )),
        Ability::cycling(mana("{W}{U}{B}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
