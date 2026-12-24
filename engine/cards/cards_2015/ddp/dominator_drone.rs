// Generated from the card store by `just card header`: notes go below the end marker.
//! Dominator Drone {2}{B}
//! Creature — Eldrazi Drone, 3/2
//!
//! Devoid (This card has no color.)
//! Ingest (Whenever this creature deals combat damage to a player, that player exiles the top card
//! of their library.)
//! When this creature enters, if you control another colorless creature, each opponent loses 2
//! life.
// End of the generated card header.
// Phase draft 5bf928a677cd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DominatorDrone
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::INGEST,
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::Other(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Colorless,
                    ]),
                })),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&lose_life(each_opponent(), 2)),
    ])
    .card();
