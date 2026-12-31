// Generated from the card store by `just card header`: notes go below the end marker.
//! Squirrel Squatters {3}{G}{G}
//! Creature — Squirrel, 4/4
//!
//! When this creature enters, open an Attraction. (Put the top card of your Attraction deck onto
//! the battlefield.)
//! Whenever this creature attacks, create a 1/1 green Squirrel creature token that's tapped and
//! attacking for each Attraction you've visited this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Squirrel Squatters
static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::SquirrelSquatters
    .abilities(&[
        when_enters(&open_attractions(you(), 1)),
        whenever_attacks(&create_tokens_arriving(
            you(),
            &SQUIRREL,
            Amount::Tally(Players::You, Tally::AttractionsVisited, Span::ThisTurn),
            Arrival::attacking(each_opponent()),
        )),
    ])
    .card()
    .creating(&[&SQUIRREL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SQUATTERS: &str = Card::SquirrelSquatters;
    const BOOTH: &str = Card::InformationBooth;
    /// Its enters trigger rolls to visit.
    const CUTTER: &str = Card::LineCutter;
    const SHATTER: &str = Card::Shatter;
    const SQUIRREL: &str = "Squirrel Token";
    const LIBRARY: &[&str] = &[Card::Island, Card::Island, Card::Island];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("two Attractions visited make two attacking Squirrels")
            .interaction(&[BOOTH, CUTTER])
            .battlefield(
                P0,
                &[
                    SQUATTERS,
                    BOOTH,
                    BOOTH,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .library(P0, LIBRARY)
            .rolls(&[6])
            .hand(P0, &[CUTTER])
            .actions(&[
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, BOOTH),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SQUATTERS),
                Resolve,
                ME.controls(SQUIRREL, 2),
                ME.attacking(SQUIRREL, 2),
                ME.tapped(SQUIRREL, 2),
            ]),
        Scenario::new("a visited Attraction that left still makes a Squirrel")
            .interaction(&[BOOTH, CUTTER, SHATTER])
            .battlefield(
                P0,
                &[
                    SQUATTERS,
                    BOOTH,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .library(P0, LIBRARY)
            .rolls(&[6])
            .hand(P0, &[CUTTER, SHATTER])
            .actions(&[
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                Resolve,
                ME.casts(SHATTER),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SQUATTERS),
                Resolve,
                ME.controls(SQUIRREL, 1),
            ]),
        Scenario::new("no Squirrel after a roll that visits nothing")
            .interaction(&[BOOTH, CUTTER])
            .battlefield(
                P0,
                &[
                    SQUATTERS,
                    BOOTH,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .rolls(&[1])
            .hand(P0, &[CUTTER])
            .actions(&[
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SQUATTERS),
                Resolve,
                ME.controls(SQUIRREL, 0),
            ]),
        Scenario::new("last turn's visit makes no Squirrel")
            .interaction(&[BOOTH, CUTTER])
            .battlefield(
                P0,
                &[
                    SQUATTERS,
                    BOOTH,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .library(P0, LIBRARY)
            .library(P1, LIBRARY)
            .rolls(&[6, 1])
            .hand(P0, &[CUTTER])
            .actions(&[
                ME.casts(CUTTER),
                Resolve,
                Resolve,
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SQUATTERS),
                ME.done_attacking(),
                Resolve,
                ME.controls(SQUIRREL, 0),
            ]),
    ];
}
