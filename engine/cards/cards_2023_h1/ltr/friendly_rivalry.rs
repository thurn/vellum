// Generated from the card store by `just card header`: notes go below the end marker.
//! Friendly Rivalry {R}{G}
//! Instant
//!
//! Target creature you control and up to one other target legendary creature you control each deal
//! damage equal to their power to target creature you don't control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SOURCES: Objects = Objects::And(&nth_target(0), &nth_target(1));

pub static CARD: CardDef = Printed::FriendlyRivalry
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                    Filter::Whose(&Players::You),
                ]),
            )
            .distinct(),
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
