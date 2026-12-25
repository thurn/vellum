// Generated from the card store by `just card header`: notes go below the end marker.
//! Scute Mob {G}
//! Creature — Insect, 1/1
//!
//! At the beginning of your upkeep, if you control five or more lands, put four +1/+1 counters on
//! this creature.
// End of the generated card header.
// Provisional (unread 28bb7d53c6e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScuteMob
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 4)),
    ])
    .card();
