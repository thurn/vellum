// Generated from the card store by `just card header`: notes go below the end marker.
//! Panacea {4}
//! Artifact
//!
//! {X}{X}, {T}: Prevent the next X damage that would be dealt to any target this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Prevention;

pub static CARD: CardDef = Printed::Panacea
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&prevent_damage(
                Recipients::Permanents(target()),
                Prevention::NextAmount(&Amount::X),
                None,
                PreventSide::To,
                false,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
