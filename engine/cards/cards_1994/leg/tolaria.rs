// Generated from the card store by `just card header`: notes go below the end marker.
//! Tolaria
//! Legendary Land
//!
//! {T}: Add {U}.
//! {T}: Target creature loses banding and all "bands with other" abilities until end of turn.
//! Activate only during any upkeep step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tolaria
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::TAP)
            .only_if(&during(None, TurnPoint::Step(TurnStep::Upkeep)))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::LoseKeywords(Keywords::BANDING),
                    Modification::LoseBandsWithOther,
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
