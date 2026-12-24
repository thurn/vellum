// Generated from the card store by `just card header`: notes go below the end marker.
//! Tranquil Landscape
//! Land
//!
//! {T}: Add {C}.
//! {T}, Sacrifice this land: Search your library for a basic Forest, Plains, or Island card, put it
//! onto the battlefield tapped, then shuffle.
//! Cycling {G}{W}{U} ({G}{W}{U}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TranquilLandscape
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(tap_and_sacrifice()).effect(&search(
            you(),
            Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Subtype(Subtype::Plains),
                    Filter::Subtype(Subtype::Island),
                ]),
            ]),
            Found::OntoBattlefieldTapped,
        )),
        Ability::cycling(mana("{G}{W}{U}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
