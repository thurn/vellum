// Generated from the card store by `just card header`: notes go below the end marker.
//! Urborg
//! Legendary Land
//!
//! {T}: Add {B}.
//! {T}: Target creature loses first strike or swampwalk until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Urborg
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&one_of(&[
                modify(
                    target(),
                    &[Modification::LoseKeywords(Keywords::FIRST_STRIKE)],
                    Duration::EndOfTurn,
                ),
                modify(
                    target(),
                    &[Modification::LoseKeywords(Keywords::SWAMPWALK)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
