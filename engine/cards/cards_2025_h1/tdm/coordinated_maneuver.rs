// Generated from the card store by `just card header`: notes go below the end marker.
//! Coordinated Maneuver {1}{W}
//! Instant
//!
//! Choose one —
//! • Coordinated Maneuver deals damage equal to the number of creatures you control to target
//! creature or planeswalker.
//! • Destroy target enchantment.
// End of the generated card header.
// Provisional (unread 6107c69e2f77, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoordinatedManeuver
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            },
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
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
