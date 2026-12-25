// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani's Comrade {1}{G}
//! Creature — Elf Soldier, 2/2
//!
//! Trample
//! At the beginning of combat on your turn, if you control an Ajani planeswalker, put a +1/+1
//! counter on this creature.
// End of the generated card header.
// Provisional (unread cd2fd598a5d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AjanisComrade
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Subtype(Subtype::Ajani),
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
