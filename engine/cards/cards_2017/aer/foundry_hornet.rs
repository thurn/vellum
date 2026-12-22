// Generated from the card store by `just card header`: notes go below the end marker.
//! Foundry Hornet {3}{B}
//! Creature — Insect, 2/3
//!
//! Flying
//! When this creature enters, if you control a creature with a +1/+1 counter on it, creatures your
//! opponents control get -1/-1 until end of turn.
// End of the generated card header.
// Phase draft f35c17ad80a6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoundryHornet
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    with_counter(CounterKind::PlusOne),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ))])
    .card();
