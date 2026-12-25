// Generated from the card store by `just card header`: notes go below the end marker.
//! Glint Weaver {5}{G}{G}
//! Creature — Spider, 3/3
//!
//! Reach
//! When this creature enters, distribute three +1/+1 counters among one, two, or three target
//! creatures, then you gain life equal to the greatest toughness among creatures you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlintWeaver
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature().range(1, 3))
        .effect(&sequence(&[
            distribute_counters(CounterKind::PlusOne, 3),
            Effect::GainLife {
                player: you(),
                amount: Amount::Greatest(
                    Stat::Toughness,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
