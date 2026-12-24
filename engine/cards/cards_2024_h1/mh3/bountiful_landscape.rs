// Generated from the card store by `just card header`: notes go below the end marker.
//! Bountiful Landscape
//! Land
//!
//! {T}: Add {C}.
//! {T}, Sacrifice this land: Search your library for a basic Forest, Island, or Mountain card, put
//! it onto the battlefield tapped, then shuffle.
//! Cycling {G}{U}{R} ({G}{U}{R}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BountifulLandscape
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(tap_and_sacrifice()).effect(&search(
            you(),
            Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Subtype(Subtype::Island),
                    Filter::Subtype(Subtype::Mountain),
                ]),
            ]),
            Found::OntoBattlefieldTapped,
        )),
        Ability::cycling(mana("{G}{U}{R}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
