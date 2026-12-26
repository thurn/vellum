// Generated from the card store by `just card header`: notes go below the end marker.
//! Icebind Pillar {2}{U}
//! Snow Artifact
//!
//! {S}, {T}: Tap target artifact or creature. ({S} can be paid with one mana from a snow source.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcebindPillar
    .abilities(
        &[Ability::activated(Cost::of(mana("{S}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::Types(
                Types::ARTIFACT.union(Types::CREATURE),
            )))
            .effect(&Effect::Tap(target()))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
