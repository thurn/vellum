// Generated from the card store by `just card header`: notes go below the end marker.
//! Wisecrack {2}{R}
//! Instant
//!
//! Target creature deals damage equal to its power to itself. If that creature is attacking,
//! Wisecrack deals 2 damage to that creature's controller.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Wisecrack
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(target()),
                amount: Amount::Power(target()),
            }),
            if_then(
                Condition::Is(target(), Filter::Attacking),
                &deal_damage_to(controller_of(target()), 2),
            ),
        ]))])
    .card();
