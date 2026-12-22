// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderbolt {1}{R}
//! Instant
//!
//! Choose one —
//! • Thunderbolt deals 3 damage to target player or planeswalker.
//! • Thunderbolt deals 4 damage to target creature with flying.
// End of the generated card header.
// Phase draft 92f06b508704: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thunderbolt
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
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
        ],
        spree: false,
    })])
    .card();
