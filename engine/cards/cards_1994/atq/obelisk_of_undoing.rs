// Generated from the card store by `just card header`: notes go below the end marker.
//! Obelisk of Undoing {1}
//! Artifact
//!
//! {6}, {T}: Return target permanent you both own and control to your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObeliskOfUndoing
    .abilities(
        &[Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Owned(&Players::You),
                Filter::Whose(&Players::You),
            ])))
            .effect(&return_to_hand(target()))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
