// Generated from the card store by `just card header`: notes go below the end marker.
//! Compel Brutality {1}{G}
//! Instant
//!
//! Choose one —
//! • Target creature you control deals damage equal to its power to target creature or planeswalker
//! an opponent controls.
//! • Target planeswalker you control deals damage equal to its loyalty to target creature or
//! planeswalker an opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::CompelBrutality
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Power(target()),
            }),
            &[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::permanent(THEIRS),
            ],
        ),
        Mode::new(
            &Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Counters(target(), CounterKind::Loyalty),
            }),
            &[
                TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::You),
                ])),
                TargetSpec::permanent(THEIRS),
            ],
        ),
    ]))])
    .card();
