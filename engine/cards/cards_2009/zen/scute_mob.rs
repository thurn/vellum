// Generated from the card store by `just card header`: notes go below the end marker.
//! Scute Mob {G}
//! Creature — Insect, 1/1
//!
//! At the beginning of your upkeep, if you control five or more lands, put four +1/+1 counters on
//! this creature.
// End of the generated card header.
// Phase draft a2945812a5b4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScuteMob
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 4)),
    ])
    .card();
