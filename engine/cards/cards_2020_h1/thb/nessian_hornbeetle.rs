// Generated from the card store by `just card header`: notes go below the end marker.
//! Nessian Hornbeetle {1}{G}
//! Creature — Insect, 2/2
//!
//! At the beginning of combat on your turn, if you control another creature with power 4 or
//! greater, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 1a00727bcf2d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NessianHornbeetle
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::Other(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        power_at_least(4),
                    ]),
                })),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
