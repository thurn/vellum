// Generated from the card store by `just card header`: notes go below the end marker.
//! Blazing Sunsteel {1}{R}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 for each opponent you have.
//! Whenever equipped creature is dealt damage, it deals that much damage to any target.
//! Equip {4}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{SpecIx, Subject};

pub static CARD: CardDef = Printed::BlazingSunsteel
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::PlayerCount(Players::EachOpponent),
                &Amount::Fixed(0),
            )],
        }),
        Ability::triggered(&Trigger::is_dealt_damage(Subject::AttachedTo, false))
            .target(&TargetSpec::any_target())
            .effect(&damage_from(
                Objects::TriggeredOn,
                &Recipients::target(SpecIx::new(0)),
                Amount::Carried,
            )),
        Ability::equip(mana("{4}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
