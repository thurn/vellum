// Generated from the card store by `just card header`: notes go below the end marker.
//! Graceful Takedown {1}{G}
//! Sorcery
//!
//! Any number of target enchanted creatures you control and up to one other target creature you
//! control each deal damage equal to their power to target creature you don't control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The enchanted creatures and the one other creature, each of which deals damage.
const SOURCES: Objects = Objects::And(&nth_target(0), &nth_target(1));

pub static CARD: CardDef = Printed::GracefulTakedown
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Enchanted { ours: false },
                ]),
            ),
            TargetSpec::up_to_one(TargetKind::Permanent, creature_you_control()).distinct(),
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Whose(&Players::You)),
            ])),
        ])
        .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
            from: SOURCES,
            to: &Recipients::Permanents(nth_target(2)),
            amount: Amount::Power(SOURCES),
        }))])
    .card();
