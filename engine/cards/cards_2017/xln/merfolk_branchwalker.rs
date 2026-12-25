// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Branchwalker {1}{G}
//! Creature — Merfolk Scout, 2/1
//!
//! When this creature enters, it explores. (Reveal the top card of your library. Put that card into
//! your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card
//! back or put it into your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkBranchwalker
    .abilities(&[when_enters(&explore(this()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// P0 casts Merfolk Branchwalker, whose trigger explores the top card of `library`.
    const fn exploring(name: &'static str, library: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .at(3, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Forest; 2])
            .hand(P0, &[Card::MerfolkBranchwalker])
            .library(P0, library)
    }

    pub const SCENARIOS: &[Scenario] = &[
        exploring(
            "Merfolk Branchwalker explores a nonland and leaves it on top",
            &[Card::Oust, Card::Island],
        )
        .actions(&[
            ME.casts(Card::MerfolkBranchwalker),
            ME.no(),
            ME.counters(Card::MerfolkBranchwalker, CounterKind::PlusOne, 1),
            ME.has(Zone::Graveyard, Card::Oust, 0),
            ME.library_top(&[Card::Oust, Card::Island]),
        ]),
        exploring(
            "Merfolk Branchwalker explores a land into hand",
            &[Card::Island, Card::Oust],
        )
        .actions(&[
            ME.casts(Card::MerfolkBranchwalker),
            ME.has(Zone::Hand, Card::Island, 1),
            ME.library_top(&[Card::Oust]),
            ME.counters(Card::MerfolkBranchwalker, CounterKind::PlusOne, 0),
        ]),
    ];
}
