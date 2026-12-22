// Generated from the card store by `just card header`: notes go below the end marker.
//! Adherent of Hope {1}{W}
//! Creature — Human Soldier, 2/1
//!
//! At the beginning of combat on your turn, if you control a Basri planeswalker, put a +1/+1
//! counter on this creature.
// End of the generated card header.
// Phase draft 839d512c4de4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdherentOfHope
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Subtype(Subtype::Basri),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
