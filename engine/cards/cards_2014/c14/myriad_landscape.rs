// Generated from the card store by `just card header`: notes go below the end marker.
//! Myriad Landscape
//! Land
//!
//! This land enters tapped.
//! {T}: Add {C}.
//! {2}, {T}, Sacrifice this land: Search your library for up to two basic land cards that share a
//! land type, put them onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SEARCH: Effect = Effect::Search {
    player: Players::You,
    filter: Filter::All(&[
        Filter::Supertypes(Supertypes::BASIC),
        Filter::Types(Types::LAND),
    ]),
    count: Amount::Fixed(2),
    found: Found::TappedSharingLandType,
};

pub static CARD: CardDef = Printed::MyriadLandscape
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&SEARCH),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
