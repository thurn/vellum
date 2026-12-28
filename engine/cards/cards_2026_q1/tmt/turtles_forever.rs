// Generated from the card store by `just card header`: notes go below the end marker.
//! Turtles Forever {3}{W}
//! Instant
//!
//! Search your library and/or outside the game for exactly four legendary creature cards you own
//! with different names, then reveal those cards. An opponent chooses two of them. Put the chosen
//! cards into your hand and shuffle the rest into your library.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurtlesForever
    .abilities(&[
        Ability::spell().effect(&Effect::Bring(Bring::SearchOutsideSplit {
            filter: Filter::All(&[
                Filter::Supertypes(Supertypes::LEGENDARY),
                Filter::Types(Types::CREATURE),
            ]),
            count: 4,
            keep: 2,
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TURTLES: &str = Card::TurtlesForever;
    const THALIA: &str = Card::ThaliaGuardianOfThraben;
    const RAGAVAN: &str = Card::RagavanNimblePilferer;
    const KRENKO: &str = Card::KrenkoMobBoss;
    const TALRAND: &str = Card::TalrandSkySummoner;
    const THIRD: Player = Player(P2);
    const BASE: Scenario = Scenario::setup()
        .hand(P0, &[TURTLES])
        .battlefield(P0, &[Card::Plains; 4])
        .library(P0, &[THALIA, RAGAVAN, Card::Island])
        .sideboard(P0, &[KRENKO, TALRAND])
        .interaction(&[THALIA, RAGAVAN, KRENKO, TALRAND]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("the opponent keeps two of four from the library and outside the game")
            .actions(&[
                ME.casts(TURTLES),
                Resolve,
                ME.picks_up_to(THALIA),
                ME.picks(RAGAVAN),
                ME.picks(KRENKO),
                THEM.picks(THALIA),
                THEM.picks(KRENKO),
                ME.has(Zone::Hand, THALIA, 1),
                ME.has(Zone::Hand, KRENKO, 1),
                ME.has(Zone::Library, RAGAVAN, 1),
                ME.has(Zone::Library, TALRAND, 1),
                ME.has(Zone::Graveyard, TURTLES, 1),
            ]),
        BASE.titled("once a card is found, nothing may be cast from the library")
            .interaction(&[THALIA, RAGAVAN, KRENKO, TALRAND, Card::PanglacialWurm])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .library(P0, &[THALIA, RAGAVAN, Card::PanglacialWurm])
            .actions(&[
                ME.casts(TURTLES),
                Resolve,
                ME.picks_up_to(THALIA),
                ME.picks(RAGAVAN),
                ME.picks(KRENKO),
                THEM.picks(THALIA),
                THEM.picks(KRENKO),
                ME.has(Zone::Library, Card::PanglacialWurm, 1),
            ]),
        BASE.titled("the searcher may fail to find").actions(&[
            ME.casts(TURTLES),
            Resolve,
            ME.done_picking(),
            ME.has(Zone::Hand, THALIA, 0),
            ME.has(Zone::Library, THALIA, 1),
            ME.has(Zone::Graveyard, TURTLES, 1),
        ]),
        BASE.titled("with an empty sideboard two copies of a name count once")
            .interaction(&[THALIA, RAGAVAN, KRENKO])
            .library(P0, &[THALIA, THALIA, RAGAVAN, KRENKO])
            .sideboard(P0, &[])
            .actions(&[
                ME.casts(TURTLES),
                Resolve,
                ME.has(Zone::Hand, THALIA, 0),
                ME.has(Zone::Library, THALIA, 2),
                ME.has(Zone::Graveyard, TURTLES, 1),
            ]),
        BASE.titled("with three players the searcher picks the opponent who chooses")
            .seats(3)
            .actions(&[
                ME.casts(TURTLES),
                Resolve,
                ME.picks_up_to(THALIA),
                ME.picks(RAGAVAN),
                ME.picks(KRENKO),
                ME.chooses_player(THIRD),
                THIRD.picks(RAGAVAN),
                THIRD.picks(TALRAND),
                ME.has(Zone::Hand, RAGAVAN, 1),
                ME.has(Zone::Hand, TALRAND, 1),
                ME.has(Zone::Hand, THALIA, 0),
            ]),
        BASE.titled("a player who can't search libraries still searches outside the game")
            .interaction(&[THALIA, RAGAVAN, KRENKO, TALRAND, Card::LeoninArbiter])
            .battlefield(P1, &[Card::LeoninArbiter])
            .sideboard(P0, &[THALIA, RAGAVAN, KRENKO, TALRAND])
            .library(P0, &[Card::Island])
            .actions(&[
                ME.casts(TURTLES),
                Resolve,
                ME.picks_up_to(THALIA),
                ME.picks(RAGAVAN),
                ME.picks(KRENKO),
                THEM.picks(THALIA),
                THEM.picks(RAGAVAN),
                ME.has(Zone::Hand, THALIA, 1),
                ME.has(Zone::Library, KRENKO, 1),
                ME.has(Zone::Library, TALRAND, 1),
            ]),
    ];
}
