// Generated from the card store by `just card header`: notes go below the end marker.
//! Congregation at Dawn {G}{G}{W}
//! Instant
//!
//! Search your library for up to three creature cards, reveal them, then shuffle and put those
//! cards on top in any order.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CongregationAtDawn
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: you(),
        filter: Filter::Types(Types::CREATURE),
        count: Amount::Fixed(3),
        found: Found::RevealOnTopAfterShuffle,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DAWN: &str = Card::CongregationAtDawn;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] = &[
        // Only two creature cards are there to find. Both go on top after the shuffle, in the
        // order their owner picks, from the top down.
        Scenario::new("Congregation at Dawn: two creature cards stacked in the chosen order")
            .hand(P0, &[DAWN])
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Plains])
            .library(
                P0,
                &[Card::Plains, BEARS, Card::Island, GIANT, Card::Forest],
            )
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.casts(DAWN),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.picks_up_to(GIANT),
                ME.picks(GIANT),
                ME.library_top(&[GIANT, BEARS]),
                ME.has(Zone::Graveyard, DAWN, 1),
            ]),
    ];
}
