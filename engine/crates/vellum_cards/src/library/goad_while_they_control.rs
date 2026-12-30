//! A creature given to an opponent and goaded "for as long as they control it" ([CR 701.15a],
//! [CR 611.2b]).
//!
//! [CR 701.15a]: https://yawgatog.com/resources/magic-rules/#R70115a
//! [CR 611.2b]: https://yawgatog.com/resources/magic-rules/#R6112b

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::names;

const VISLOR: &str = names::VISLOR_TURLOUGH;
const TREASON: &str = names::ACT_OF_TREASON;

/// Player 0 casts Vislor and has player 1 gain control of it.
const GIVEN: Scenario = Scenario::setup()
    .hand(P0, &[VISLOR])
    .battlefield(
        P0,
        &[names::SWAMP, names::SWAMP, names::SWAMP, names::SWAMP],
    )
    .library(P0, &[names::SWAMP, names::SWAMP])
    .library(P1, &[names::SWAMP, names::SWAMP]);

const GIVE: [Action; 4] = [ME.casts(VISLOR), Resolve, Resolve, ME.yes()];

/// The player who gained control has to attack with it.
pub const MUST_ATTACK: &[Scenario] = &[GIVEN
    .titled("the creature you give away is goaded and attacks you")
    .actions(&[
        GIVE[0],
        GIVE[1],
        GIVE[2],
        GIVE[3],
        ME.controls(VISLOR, 0),
        advance_to(2, TurnStep::DeclareAttackers),
        THEM.attacking(VISLOR, 1),
    ])];

/// Control changes back and returns to the same player, and the goad does not start again.
pub const ENDS_FOR_GOOD: &[Scenario] = &[GIVEN
    .titled("the goad ends when control changes, and stays ended when they get it back")
    .interaction(&[TREASON])
    .hand(P0, &[VISLOR, TREASON])
    .battlefield(
        P0,
        &[
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::MOUNTAIN,
        ],
    )
    .actions(&[
        GIVE[0],
        GIVE[1],
        GIVE[2],
        GIVE[3],
        ME.casts(TREASON),
        Resolve,
        ME.controls(VISLOR, 1),
        // It has haste, so you are asked about attacking with it this turn.
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.done_attacking(),
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.controls(VISLOR, 1),
        THEM.deciding(DecisionKind::Attacker, 2),
        THEM.done_attacking(),
        advance_to(2, TurnStep::DeclareAttackers),
        THEM.attacking(VISLOR, 0),
    ])];

/// With two opponents, you choose who gains control, and it has to attack the other one.
pub const ANOTHER_PLAYER: &[Scenario] =
    &[
        Scenario::new("the creature given to one of two opponents attacks the other")
            .seats(3)
            .format(GameFormat::Commander)
            .at(1, P0, TurnStep::PrecombatMain)
            .command_zone(P0, &[names::GRIZZLY_BEARS])
            .command_zone(P1, &[names::GRIZZLY_BEARS])
            .command_zone(P2, &[names::GRIZZLY_BEARS])
            .library(P0, &[names::SWAMP, names::SWAMP])
            .library(P1, &[names::SWAMP, names::SWAMP])
            .library(P2, &[names::SWAMP, names::SWAMP])
            .hand(P0, &[VISLOR])
            .battlefield(
                P0,
                &[names::SWAMP, names::SWAMP, names::SWAMP, names::SWAMP],
            )
            .actions(&[
                GIVE[0],
                GIVE[1],
                GIVE[2],
                GIVE[3],
                ME.answers(
                    DecisionKind::ChooseObject,
                    Pick::Player {
                        player: Player(P1).seat(),
                    },
                ),
                ME.controls(VISLOR, 0),
                advance_to(2, TurnStep::DeclareAttackers),
                Player(P1).attacking(VISLOR, 1),
                advance_to(2, TurnStep::PostcombatMain),
                Player(P0).life(40),
                Player(P2).life(38),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (VISLOR, MUST_ATTACK),
    (VISLOR, ENDS_FOR_GOOD),
    (VISLOR, ANOTHER_PLAYER),
];
