// Generated from the card store by `just card header`: notes go below the end marker.
//! Ready to Rumble {4}{R}
//! Sorcery
//!
//! Choose one —
//! • Ready to Rumble deals 5 damage to target creature or planeswalker.
//! • Destroy target artifact.
// End of the generated card header.
// Provisional (unread 735e89ebda43, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReadyToRumble
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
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
                Filter::Types(Types::ARTIFACT),
            )],
        ),
    ]))])
    .card();
