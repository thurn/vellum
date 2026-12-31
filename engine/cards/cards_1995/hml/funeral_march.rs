// Generated from the card store by `just card header`: notes go below the end marker.
//! Funeral March {1}{B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature leaves the battlefield, its controller sacrifices a creature of their
//! choice.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FuneralMarch
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Leaves,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&sacrifice_chosen(
            Players::ControllerOf(Objects::TriggeredOn),
            creature(),
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
