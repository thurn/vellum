// Generated from the card store by `just card header`: notes go below the end marker.
//! Ram Through {1}{G}
//! Instant
//!
//! Target creature you control deals damage equal to its power to target creature you don't
//! control. If the creature you control has trample, excess damage is dealt to that creature's
//! controller instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RamThrough
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[creature(), Filter::Not(&yours())])),
        ])
        .effect(&Effect::If {
            condition: Condition::Is(target(), Filter::Keywords(Keywords::TRAMPLE)),
            then: &Effect::Damage(DamageInstruction::DealDamageFromExcess {
                from: target(),
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Power(target()),
            }),
            otherwise: Some(&damage_from(
                target(),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(target()),
            )),
        })])
    .card();
