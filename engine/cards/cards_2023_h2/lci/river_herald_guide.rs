// Generated from the card store by `just card header`: notes go below the end marker.
//! River Herald Guide {2}{G}
//! Creature — Merfolk Scout, 3/1
//!
//! Vigilance
//! When this creature enters, it explores. (Reveal the top card of your library. Put that card into
//! your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card
//! back or put it into your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverHeraldGuide
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&explore(this()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const fn guide(name: &'static str, library: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .at(4, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Forest; 3])
            .hand(P0, &[Card::RiverHeraldGuide])
            .library(P0, library)
    }

    pub const SCENARIOS: &[Scenario] = &[
        guide(
            "River Herald Guide explores a nonland into the graveyard",
            &[Card::Oust, Card::Island],
        )
        .actions(&[
            ME.casts(Card::RiverHeraldGuide),
            ME.yes(),
            ME.counters(Card::RiverHeraldGuide, CounterKind::PlusOne, 1),
            ME.has(Zone::Graveyard, Card::Oust, 1),
            ME.library_top(&[Card::Island]),
        ]),
        guide(
            "River Herald Guide explores a land into hand",
            &[Card::Island, Card::Oust],
        )
        .actions(&[
            ME.casts(Card::RiverHeraldGuide),
            ME.has(Zone::Hand, Card::Island, 1),
            ME.counters(Card::RiverHeraldGuide, CounterKind::PlusOne, 0),
            ME.library_top(&[Card::Oust]),
        ]),
        guide("River Herald Guide explores an empty library", &[]).actions(&[
            ME.casts(Card::RiverHeraldGuide),
            ME.counters(Card::RiverHeraldGuide, CounterKind::PlusOne, 1),
        ]),
    ];
}
