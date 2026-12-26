// Generated from the card store by `just card header`: notes go below the end marker.
//! Unleash the Inferno {1}{B}{R}{G}
//! Instant
//!
//! Unleash the Inferno deals 7 damage to target creature or planeswalker. When it deals excess
//! damage this way, destroy target artifact or enchantment an opponent controls with mana value
//! less than or equal to that amount of excess damage.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnleashTheInferno
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(7),
                },
                reflexive_carrying(
                    Condition::Compare(
                        Amount::ExcessDamage(target()),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    1,
                    &Amount::ExcessDamage(target()),
                ),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
                Filter::Whose(&Players::EachOpponent),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::AtMost,
                    StatValue::Amount(&Amount::Carried),
                ),
            ])))
            .effect(&destroy(target())),
    ])
    .card();
