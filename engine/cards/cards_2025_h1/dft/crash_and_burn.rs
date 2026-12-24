// Generated from the card store by `just card header`: notes go below the end marker.
//! Crash and Burn {3}{R}
//! Instant
//!
//! Choose one —
//! • Destroy target Vehicle.
//! • Crash and Burn deals 6 damage to target creature or planeswalker.
// End of the generated card header.
// Provisional (unread 220aa30a0ceb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrashAndBurn
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Vehicle),
            )],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            },
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            )],
        ),
    ]))])
    .card();
