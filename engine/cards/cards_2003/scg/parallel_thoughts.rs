// Generated from the card store by `just card header`: notes go below the end marker.
//! Parallel Thoughts {3}{U}{U}
//! Enchantment
//!
//! When this enchantment enters, search your library for seven cards, exile them in a face-down
//! pile, and shuffle that pile. Then shuffle your library.
//! If you would draw a card, you may instead put the top card of the pile you exiled into your
//! hand.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParallelThoughts
    .abilities(&[
        // The search shuffles the library once its cards are exiled.
        when_enters(&Effect::Search {
            player: you(),
            filter: Filter::Any,
            count: Amount::Fixed(7),
            found: Found::ExileFaceDown,
        }),
        // Nobody may look at a shuffled face-down pile, so its top card is any one of its
        // cards at random.
        Ability::replacing(&Replacement::may_replace_draws(Players::You)).effect(&sequence(&[
            // "The pile you exiled": a player who gains control of this exiled none, and only
            // skips the draw.
            choose_at_random(matching(
                &Objects::ExiledWithThis,
                Filter::Owned(&Players::You),
            )),
            return_to_hand(those()),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THOUGHTS: &str = Card::ParallelThoughts;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Parallel Thoughts exiles seven cards and leaves the rest of the library")
            .battlefield(P0, &[Card::Island; 5])
            .hand(P0, &[THOUGHTS])
            .library(P0, &[Card::Swamp; 8])
            .actions(&[
                ME.casts(THOUGHTS),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, Card::Swamp, 7),
                ME.library_top(&[Card::Swamp]),
            ]),
        Scenario::new("Parallel Thoughts shuffles the library once on entering")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::PsychogenicProbe,
                ],
            )
            .interaction(&[Card::PsychogenicProbe])
            .hand(P0, &[THOUGHTS])
            .library(P0, &[Card::Swamp; 8])
            .actions(&[
                ME.casts(THOUGHTS),
                Resolve,
                Resolve,
                advance_to(2, TurnStep::Upkeep),
                ME.life(18),
            ]),
        // The second replaced draw finds the pile empty and is skipped, so the empty library
        // costs nothing.
        Scenario::new("Parallel Thoughts draws from its pile and then skips draws")
            .battlefield(P0, &[Card::Island; 5])
            .hand(P0, &[THOUGHTS])
            .library(P0, &[Card::Swamp])
            .library(P1, &[Card::Swamp; 5])
            .actions(&[
                ME.casts(THOUGHTS),
                Resolve,
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                ME.passes(),
                ME.yes(),
                ME.has(Zone::Hand, Card::Swamp, 1),
                advance_to(5, TurnStep::Upkeep),
                ME.passes(),
                ME.yes(),
                ME.has(Zone::Hand, Card::Swamp, 1),
                ME.life(20),
            ]),
    ];
}
