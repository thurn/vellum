// Generated from the card store by `just card header`: notes go below the end marker.
//! Foe-liage {3}{G}
//! Creature — Plant Mutant, 3/3
//!
//! Whenever a land enters during your turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 40fcad291b80: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoeLiage
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::A(Filter::Types(Types::LAND)),
            )
        },
    )
    .triggers_while(&Condition::TurnOf(Players::You))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
