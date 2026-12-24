// Generated from the card store by `just card header`: notes go below the end marker.
//! Nasty Little Rabbit {G}
//! Creature — Rabbit, 1/2
//!
//! Ferocious — At the beginning of combat on your turn, if you control a creature with power 4 or
//! greater, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 5533eee2d486, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NastyLittleRabbit
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        power_at_least(4),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Ferocious")])
    .card();
