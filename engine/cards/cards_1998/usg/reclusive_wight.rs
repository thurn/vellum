// Generated from the card store by `just card header`: notes go below the end marker.
//! Reclusive Wight {3}{B}
//! Creature — Zombie Minion, 4/4
//!
//! At the beginning of your upkeep, if you control another nonland permanent, sacrifice this
//! creature.
// End of the generated card header.
// Phase draft 75010e68176f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReclusiveWight
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::Other(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Not(&Filter::Types(Types::LAND)),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                })),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sacrifice(this())),
    ])
    .card();
