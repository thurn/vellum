// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderbolt {1}{R}
//! Instant
//!
//! Choose one —
//! • Thunderbolt deals 3 damage to target player or planeswalker.
//! • Thunderbolt deals 4 damage to target creature with flying.
// End of the generated card header.
// Provisional (unread 505bd00cdb54, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thunderbolt
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &deal_damage_to_any_target(3),
            &[TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            )],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            )],
        ),
    ]))])
    .card();
