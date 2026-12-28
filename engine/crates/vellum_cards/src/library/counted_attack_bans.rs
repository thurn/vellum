//! A ban on attacking whose limit is counted as attackers are declared: "Creatures with power
//! greater than the number of cards in your hand can't attack." ([CR 508.1c]).
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{GameFormat, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, THEM, advance_to};

use crate::names;

const BRIDGE: &str = names::ENSNARING_BRIDGE;
/// A 2/2 and a 3/3.
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const BOLT: &str = names::LIGHTNING_BOLT;
const PLAINS: &str = names::PLAINS;

/// Player 0 has the ban, and player 1 attacks on turn 2.
const BANNING: Scenario = Scenario::setup()
    .battlefield(P0, &[BRIDGE])
    .battlefield(P1, &[BEARS, GIANT]);

/// The hand counted is that of the ban's controller, never the attacking player's.
pub const BY_ITS_CONTROLLERS_HAND: &[Scenario] = &[
    BANNING
        .titled(
            "a creature attacks if its power is no greater than the hand of the ban's controller",
        )
        .hand(P0, &[PLAINS, PLAINS])
        .hand(P1, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // Done and the 2/2.
            THEM.deciding(DecisionKind::Attacker, 2),
            THEM.attacks_with(BEARS),
            advance_to(2, TurnStep::DeclareAttackers),
            THEM.attacking(BEARS, 1),
            THEM.attacking(GIANT, 0),
        ]),
    BANNING
        .titled("with no cards in hand no creature with power attacks")
        .hand(P1, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            advance_to(2, TurnStep::PostcombatMain),
            THEM.tapped(BEARS, 0),
            THEM.tapped(GIANT, 0),
            ME.life(20),
        ]),
    BANNING
        .titled("each of two bans counts the hand of its own controller")
        .hand(P0, &[PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[BRIDGE, BEARS, GIANT])
        .actions(&[
            // Player 1 has only the card drawn this turn.
            advance_to(2, TurnStep::PostcombatMain),
            THEM.has_cards(vellum_engine::Zone::Hand, 1),
            THEM.tapped(BEARS, 0),
            THEM.tapped(GIANT, 0),
            ME.life(20),
        ]),
];

/// The hand is counted only as attackers are declared, so a creature that has attacked goes on
/// attacking when the hand shrinks.
pub const ONCE_DECLARED: &[Scenario] = &[BANNING
    .titled("a creature that has attacked stays in combat when the hand shrinks")
    .interaction(&[BOLT])
    .hand(P0, &[BOLT, PLAINS])
    .battlefield(P0, &[BRIDGE, names::MOUNTAIN])
    .actions(&[
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        ME.passes(),
        THEM.attacks_with(BEARS),
        advance_to(2, TurnStep::DeclareAttackers),
        THEM.attacking(BEARS, 1),
        THEM.passes(),
        ME.casts(BOLT),
        ME.targets_player(THEM),
        // Nobody can respond, so it has resolved.
        THEM.life(17),
        ME.has_cards(vellum_engine::Zone::Hand, 1),
        advance_to(2, TurnStep::PostcombatMain),
        // Removed from combat, it would have dealt no damage.
        ME.life(18),
    ])];

/// The ban is on attacking anyone, not only its controller.
pub const WITH_THREE_PLAYERS: &[Scenario] =
    &[
        Scenario::new("a ban counted by one player's hand holds for attacks on another player")
            .seats(3)
            .format(GameFormat::Commander)
            .at(1, P0, TurnStep::PrecombatMain)
            .command_zone(P0, &[BEARS])
            .command_zone(P1, &[BEARS])
            .command_zone(P2, &[BEARS])
            .library(P0, &[PLAINS, PLAINS])
            .library(P1, &[PLAINS, PLAINS])
            .library(P2, &[PLAINS, PLAINS])
            .hand(P0, &[PLAINS, PLAINS])
            .hand(P2, &[PLAINS, PLAINS, PLAINS])
            .battlefield(P0, &[BRIDGE])
            .battlefield(P1, &[BEARS, GIANT])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                Player(P1).passes(),
                Player(P1).deciding(DecisionKind::Attacker, 2),
                Player(P1).attacks_with(BEARS),
                Player(P1).answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                advance_to(2, TurnStep::PostcombatMain),
                Player(P0).life(40),
                Player(P2).life(38),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BRIDGE, BY_ITS_CONTROLLERS_HAND),
    (BRIDGE, ONCE_DECLARED),
    (BRIDGE, WITH_THREE_PLAYERS),
];
