// Generated from the card store by `just card header`: notes go below the end marker.
//! Rebbec, Architect of Ascension {3}{W}
//! Legendary Creature — Human Artificer, 3/4
//!
//! Artifacts you control have protection from each mana value among artifacts you control.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACTS: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
};

pub static CARD: CardDef = Printed::RebbecArchitectOfAscension
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: ARTIFACTS,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::ManaValuesOf(
                &ARTIFACTS,
            ))],
        }),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
