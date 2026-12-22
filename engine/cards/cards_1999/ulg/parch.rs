// Generated from the card store by `just card header`: notes go below the end marker.
//! Parch {1}{R}
//! Instant
//!
//! Choose one —
//! • Parch deals 2 damage to any target.
//! • Parch deals 4 damage to target blue creature.
// End of the generated card header.
// Phase draft c56fc894b1db: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Parch
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(&deal_damage_to_any_target(2), &[TargetSpec::any_target()]),
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(4),
                },
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLUE)]),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
