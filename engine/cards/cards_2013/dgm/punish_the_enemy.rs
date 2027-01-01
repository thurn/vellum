// Generated from the card store by `just card header`: notes go below the end marker.
//! Punish the Enemy {4}{R}
//! Instant
//!
//! Punish the Enemy deals 3 damage to target player or planeswalker and 3 damage to target
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::PunishTheEnemy
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ),
            TargetSpec::creature(),
        ])
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[
                (Recipients::target(SpecIx::new(0)), Amount::Fixed(3)),
                (Recipients::Permanents(nth_target(1)), Amount::Fixed(3)),
            ],
        }))])
    .card();
