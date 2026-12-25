// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Rage {R}
//! Instant
//!
//! Reckless Rage deals 4 damage to target creature you don't control and 2 damage to target
//! creature you control.
// End of the generated card header.
// Provisional (unread 70172a7533f1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessRage
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
        ])
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            Effect::DealDamage {
                to: Recipients::Permanents(nth_target(1)),
                amount: Amount::Fixed(2),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
