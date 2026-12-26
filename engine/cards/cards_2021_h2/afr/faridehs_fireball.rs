// Generated from the card store by `just card header`: notes go below the end marker.
//! Farideh's Fireball {3}{R}{R}
//! Instant
//!
//! Farideh's Fireball deals 5 damage to target creature or planeswalker. Roll a d20.
//! 1—9 | Farideh's Fireball deals 2 damage to each player.
//! 10—20 | Farideh's Fireball deals 2 damage to each opponent.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaridehsFireball
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            Effect::roll_d(
                20,
                &[
                    row(1, 9, &[deal_damage_to(each_player(), 2)]),
                    row(10, 20, &[deal_damage_to(each_opponent(), 2)]),
                ],
            ),
        ]))])
    .card();
