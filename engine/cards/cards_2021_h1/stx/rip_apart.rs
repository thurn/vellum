// Generated from the card store by `just card header`: notes go below the end marker.
//! Rip Apart {R}{W}
//! Sorcery
//!
//! Choose one —
//! • Rip Apart deals 3 damage to target creature or planeswalker.
//! • Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (unread 4f8fa06bb5ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RipApart
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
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
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            )],
        ),
    ]))])
    .card();
