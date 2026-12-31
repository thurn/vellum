// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra Avenger {W}{W}
//! Creature — Angel, 3/3
//!
//! You can't cast Serra Avenger during your first, second, or third turns of the game.
//! Flying, vigilance
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerraAvenger
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .cast_only_if(&Condition::NOT_IN_YOUR_FIRST_THREE_TURNS)
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AVENGER: &str = Card::SerraAvenger;

    const fn offered(available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: AVENGER,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        // Turn 7 of the game is its caster's fourth: the first on which it can be cast.
        Scenario::new("Serra Avenger waits for your fourth turn")
            .hand(P0, &[AVENGER, Card::Plains])
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .library(P0, &[Card::Plains; 6])
            .library(P1, &[Card::Plains; 6])
            .actions(&[
                offered(false),
                advance_to(5, TurnStep::PrecombatMain),
                offered(false),
                advance_to(7, TurnStep::PrecombatMain),
                offered(true),
                ME.casts(AVENGER),
                Resolve,
                ME.has(Zone::Battlefield, AVENGER, 1),
            ]),
        Scenario::new("testwithextraturns")
            .titled("Serra Avenger can be cast on its controller's fourth turn after extra turns")
            .interaction(&["Time Warp"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "Plains", "Plains", "Plains", "Plains", "Plains", "Island", "Island",
                ],
            )
            .hand(
                P0,
                &["Time Warp", "Time Warp", "Time Warp", "Serra Avenger"],
            )
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Time Warp"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::cast(P0, "Time Warp"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Time Warp"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Serra Avenger"),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 4,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Time Warp"),
                    count: 3,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Serra Avenger",
                    count: 1,
                }),
            ]),
    ];
}
