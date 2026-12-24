// Generated from the card store by `just card header`: notes go below the end marker.
//! Branching Bolt {1}{R}{G}
//! Instant
//!
//! Choose one or both —
//! • Branching Bolt deals 3 damage to target creature with flying.
//! • Branching Bolt deals 3 damage to target creature without flying.
// End of the generated card header.
// Provisional (unread c4ee70d880ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BranchingBolt
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(3),
                },
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Keywords(Keywords::FLYING),
                    ]),
                )],
            ),
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(3),
                },
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                    ]),
                )],
            ),
        ],
    ))])
    .card();
