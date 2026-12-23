// Generated from the card store by `just card header`: notes go below the end marker.
//! Colleen Wing, Street Samurai {1}{W}
//! Legendary Creature — Human Samurai Hero, 2/2
//!
//! Whenever you cast a spell that targets a creature you control, put a +1/+1 counter on Colleen
//! Wing. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Phase draft 23e24f9033d5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColleenWingStreetSamurai
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Targets {
            what: &Recipients::Permanents(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            }),
            only: false,
        },
    ))
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        scry(you(), 1),
    ]))])
    .card();
