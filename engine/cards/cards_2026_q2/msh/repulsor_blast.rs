// Generated from the card store by `just card header`: notes go below the end marker.
//! Repulsor Blast {3}{R}
//! Sorcery
//!
//! Teamwork 2 (As an additional cost to cast this spell, you may tap any number of creatures you
//! control with total power 2 or more.)
//! Repulsor Blast deals 5 damage to target creature. If this spell was cast using teamwork, it also
//! deals 2 damage to that creature's controller.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RepulsorBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            if_then(
                Condition::Paid(CastingKind::Teamwork),
                &Effect::DealDamage {
                    to: Recipients::Players(controller_of(target())),
                    amount: Amount::Fixed(2),
                },
            ),
        ]))])
    .casting(&[CastingOption::Teamwork(2)])
    .card();
