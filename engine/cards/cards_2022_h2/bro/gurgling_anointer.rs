// Generated from the card store by `just card header`: notes go below the end marker.
//! Gurgling Anointer {2}{B}
//! Creature — Phyrexian Horror, 1/3
//!
//! Flying
//! Whenever you draw your second card each turn, put a +1/+1 counter on this creature.
//! When this creature dies, return another target creature card with mana value less than or equal
//! to this creature's power from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GurglingAnointer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) }).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&Trigger::DIES)
            .target(
                &TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::SourcePower),
                    ]),
                )
                .other(),
            )
            .effect(&return_to_battlefield(target())),
    ])
    .card();
