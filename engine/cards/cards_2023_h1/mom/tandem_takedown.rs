// Generated from the card store by `just card header`: notes go below the end marker.
//! Tandem Takedown {1}{G}{G}
//! Instant
//!
//! Up to two target creatures you control each get +1/+0 until end of turn. They each deal damage
//! equal to their power to another target creature, planeswalker, or battle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TandemTakedown
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()).range(0, 2),
            TargetSpec::permanent(Filter::Types(
                Types::CREATURE
                    .union(Types::PLANESWALKER)
                    .union(Types::BATTLE),
            ))
            .distinct(),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ),
            Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Power(target()),
            }),
        ]))])
    .card();
