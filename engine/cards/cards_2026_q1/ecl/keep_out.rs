// Generated from the card store by `just card header`: notes go below the end marker.
//! Keep Out {1}{W}
//! Instant
//!
//! Choose one —
//! • Keep Out deals 4 damage to target tapped creature.
//! • Destroy target enchantment.
// End of the generated card header.
// Phase draft 3e4489c8912a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeepOut
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            )],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            )],
        ),
    ]))])
    .card();
