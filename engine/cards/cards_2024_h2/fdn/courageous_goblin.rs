// Generated from the card store by `just card header`: notes go below the end marker.
//! Courageous Goblin {1}{R}
//! Creature — Goblin, 2/2
//!
//! Whenever this creature attacks while you control a creature with power 4 or greater, this
//! creature gets +1/+0 and gains menace until end of turn. (It can't be blocked except by two or
//! more creatures.)
// End of the generated card header.
// Phase draft 9073e5608ae9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CourageousGoblin
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .triggers_while(&Condition::Compare(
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
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
