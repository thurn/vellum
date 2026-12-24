// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Rebuke {4}{R}
//! Sorcery
//!
//! Choose one or both —
//! • Molten Rebuke deals 5 damage to target creature or planeswalker.
//! • Destroy target Equipment.
// End of the generated card header.
// Provisional (unread 40ea39b8a370, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenRebuke
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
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
                    Filter::Subtype(Subtype::Equipment),
                )],
            ),
        ],
    ))])
    .card();
