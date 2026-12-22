// Generated from the card store by `just card header`: notes go below the end marker.
//! Bristlepack Sentry {1}{G}
//! Creature — Plant Wolf, 3/3
//!
//! Defender
//! As long as you control a creature with power 4 or greater, this creature can attack as though it
//! didn't have defender.
// End of the generated card header.
// Phase draft 29349d579802: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BristlepackSentry
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::rule_change(&attack_despite_defender(Objects::This)).only_if(&Condition::Compare(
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
        )),
    ])
    .card();
