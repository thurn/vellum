// Generated from the card store by `just card header`: notes go below the end marker.
//! Cone of Flame {3}{R}{R}
//! Sorcery
//!
//! Cone of Flame deals 1 damage to any target, 2 damage to another target, and 3 damage to a third
//! target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ConeOfFlame
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::any_target(),
            TargetSpec::any_target().distinct(),
            TargetSpec::any_target().distinct(),
        ])
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[
                (Recipients::target(SpecIx::new(0)), Amount::Fixed(1)),
                (Recipients::target(SpecIx::new(1)), Amount::Fixed(2)),
                (Recipients::target(SpecIx::new(2)), Amount::Fixed(3)),
            ],
        }))])
    .card();
