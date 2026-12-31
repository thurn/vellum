// Generated from the card store by `just card header`: notes go below the end marker.
//! Horn of Deafening {4}
//! Artifact
//!
//! {2}, {T}: Prevent all combat damage that would be dealt by target creature this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HornOfDeafening
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&prevent_all_combat_damage(target(), PreventSide::By))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
