// Generated from the card store by `just card header`: notes go below the end marker.
//! Punish the Enemy {4}{R}
//! Instant
//!
//! Punish the Enemy deals 3 damage to target player or planeswalker and 3 damage to target
//! creature.
// End of the generated card header.
// Provisional (unread e36f6ff1168e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PunishTheEnemy
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ),
            TargetSpec::creature(),
        ])
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            Effect::DealDamage {
                to: Recipients::Permanents(nth_target(1)),
                amount: Amount::Fixed(3),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
