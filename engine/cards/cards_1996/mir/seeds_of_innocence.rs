// Generated from the card store by `just card header`: notes go below the end marker.
//! Seeds of Innocence {1}{G}{G}
//! Sorcery
//!
//! Destroy all artifacts. They can't be regenerated. The controller of each of those artifacts
//! gains life equal to its mana value.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeedsOfInnocence
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy_without_regeneration(permanents(Filter::Types(Types::ARTIFACT))),
        for_each_object(
            those(),
            &Effect::GainLife {
                player: controller_of(Objects::Each),
                amount: Amount::ManaValue(Objects::Each),
            },
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
