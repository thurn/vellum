// Generated from the card store by `just card header`: notes go below the end marker.
//! Hawkeye, Bowslinger {2}{W}
//! Legendary Creature — Human Archer Hero, 3/3
//!
//! Reach, vigilance
//! Whenever you cast a spell that targets a creature, put a +1/+1 counter on Hawkeye. Scry 1. (Look
//! at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Phase draft 0015447182d1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HawkeyeBowslinger
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Targets {
            what: &Recipients::Permanents(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            }),
            only: false,
        },
    ))
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        scry(you(), 1),
    ]))])
    .card();
