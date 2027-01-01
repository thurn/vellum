// Generated from the card store by `just card header`: notes go below the end marker.
//! Drakuseth, Maw of Flames {4}{R}{R}{R}
//! Legendary Creature — Dragon, 7/7
//!
//! Flying
//! Whenever Drakuseth attacks, Drakuseth deals 4 damage to any target and 3 damage to each of up to
//! two other targets.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::DrakusethMawOfFlames
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .targeting(&[
            TargetSpec::any_target(),
            TargetSpec::any_target().range(0, 2).distinct(),
        ])
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[
                (Recipients::target(SpecIx::new(0)), Amount::Fixed(4)),
                (Recipients::target(SpecIx::new(1)), Amount::Fixed(3)),
            ],
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
