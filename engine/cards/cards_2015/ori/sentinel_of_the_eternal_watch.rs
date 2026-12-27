// Generated from the card store by `just card header`: notes go below the end marker.
//! Sentinel of the Eternal Watch {5}{W}
//! Creature — Giant Soldier, 4/6
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! At the beginning of combat on each opponent's turn, tap target creature that player controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SentinelOfTheEternalWatch
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::step(
        TurnStep::BeginningOfCombat,
        Players::EachOpponent,
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::ThatPlayer),
        ]),
    ))
    .effect(&Effect::Tap(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SENTINEL: &str = Card::SentinelOfTheEternalWatch;
    // A wall with defender asks for no attacks on its controller's turn.
    const WALL: &str = Card::WallOfStone;
    const DOMINATE: &str = Card::Dominate;
    const ISLAND: &str = Card::Island;

    const TABLE: Scenario = Scenario::setup()
        .seats(3)
        .interaction(&[WALL])
        .at(1, P0, TurnStep::Upkeep)
        .library(P0, &[Card::Plains; 3])
        .library(P1, &[Card::Plains; 3])
        .library(P2, &[Card::Plains; 3]);

    pub const SCENARIOS: &[Scenario] = &[
        TABLE
            .titled("Sentinel taps a creature of the opponent whose combat begins")
            .battlefield(P0, &[SENTINEL, WALL])
            .battlefield(P1, &[WALL])
            .battlefield(P2, &[WALL])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.tapped(WALL, 0),
                advance_to(2, TurnStep::BeginningOfCombat),
                Resolve,
                THEM.tapped(WALL, 1),
                Player(P2).tapped(WALL, 0),
                advance_to(3, TurnStep::BeginningOfCombat),
                Resolve,
                Player(P2).tapped(WALL, 1),
            ]),
        TABLE
            .titled("Sentinel asks for nothing when that player has no creature")
            .battlefield(P0, &[SENTINEL])
            .battlefield(P2, &[WALL])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PostcombatMain),
                Player(P2).tapped(WALL, 0),
            ]),
        TABLE
            .titled("Sentinel leaves a creature that changed controller untapped")
            .interaction(&[DOMINATE])
            .battlefield(
                P0,
                &[SENTINEL, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
            )
            .battlefield(P1, &[WALL])
            .hand(P0, &[DOMINATE])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.casts(DOMINATE),
                Resolve,
                ME.controls(WALL, 1),
                ME.tapped(WALL, 0),
            ]),
    ];
}
