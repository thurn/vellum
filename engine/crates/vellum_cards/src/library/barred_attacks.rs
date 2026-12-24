//! A ban on attacking one player and that player's planeswalkers, of the creatures an Aura of
//! that player's enchants ([CR 303.4e], [CR 508.1c]).
//!
//! [CR 303.4e]: https://yawgatog.com/resources/magic-rules/#R3034e
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const ERIETTE: &str = names::ERIETTE_OF_THE_CHARMED_APPLE;
const GROUND: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;
const WALKER: &str = props::PLANESWALKER.card;
const SIEGE: &str = names::INVASION_OF_ZENDIKAR;
const STRENGTH: &str = names::HOLY_STRENGTH;

/// Player 0 has Eriette, tapped so that she doesn't ask to attack, and is about to enchant a creature of player 1's.
const ENCHANTING: Scenario = Scenario::setup()
    .interaction(&[STRENGTH])
    .hand(P0, &[STRENGTH])
    .permanents(P0, &[Permanent::new(ERIETTE).tapped()])
    .battlefield(P0, &[names::PLAINS])
    .battlefield(P1, &[GROUND, FLIER]);

const ENCHANT: [Action; 3] = [ME.casts(STRENGTH), ME.targets(GROUND), Resolve];

const fn attacks(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// The opponent's creature that wears your Aura is not offered as an attacker, though its
/// controller is not the Aura's, and one that wears their own is.
pub const YOUR_AURA_BARS: &[Scenario] = &[
    ENCHANTING
        .titled("a creature enchanted by Eriette's controller can't attack them")
        .actions(&[
            ENCHANT[0],
            ENCHANT[1],
            ENCHANT[2],
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // Done and the flier.
            THEM.deciding(DecisionKind::Attacker, 2),
            THEM.attacks_with(FLIER),
            advance_to(2, TurnStep::DeclareAttackers),
            THEM.attacking(FLIER, 1),
            THEM.attacking(GROUND, 0),
        ]),
    ENCHANTING
        .titled("a creature enchanted by its own controller attacks Eriette's controller")
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P0, &[])
        .hand(P1, &[STRENGTH])
        .battlefield(P0, &[])
        .battlefield(P1, &[GROUND, names::PLAINS])
        .actions(&[
            THEM.casts(STRENGTH),
            THEM.targets(GROUND),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GROUND),
            advance_to(2, TurnStep::DeclareAttackers),
            THEM.attacking(GROUND, 1),
        ]),
];

/// The planeswalkers of the player it can't attack are out of its reach too, and a battle that
/// player protects is not.
pub const WALKERS_AND_BATTLES: &[Scenario] = &[
    ENCHANTING
        .titled("a creature Eriette bars can't attack her controller's planeswalker")
        .interaction(&[STRENGTH])
        .battlefield(P0, &[names::PLAINS, WALKER])
        .actions(&[
            ENCHANT[0],
            ENCHANT[1],
            ENCHANT[2],
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // Done and the flier.
            THEM.deciding(DecisionKind::Attacker, 2),
            THEM.attacks_with(FLIER),
            THEM.chooses(DecisionKind::AttackTarget, WALKER),
            advance_to(2, TurnStep::DeclareAttackers),
            THEM.attacking(FLIER, 1),
            THEM.attacking(GROUND, 0),
        ]),
    ENCHANTING
        .titled("a creature Eriette bars attacks a battle her controller protects")
        .interaction(&[STRENGTH, SIEGE])
        .battlefield(P1, &[GROUND, SIEGE])
        .actions(&[
            ENCHANT[0],
            ENCHANT[1],
            ENCHANT[2],
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // The battle is the one thing it can attack.
            THEM.attacks_with(GROUND),
            advance_to(2, TurnStep::DeclareAttackers),
            THEM.attacking(GROUND, 1),
            // Before the end step of turn 2, only turn 1's end step has drained.
            ME.life(21),
        ]),
];

/// Of two opponents, the creature may attack the one whose Aura does not enchant it.
pub const ANOTHER_PLAYER: &[Scenario] =
    &[
        Scenario::new("a creature Eriette bars attacks another player")
            .interaction(&[STRENGTH])
            .seats(3)
            .format(GameFormat::Commander)
            .at(1, P0, TurnStep::PrecombatMain)
            .command_zone(P0, &[FLIER])
            .command_zone(P1, &[FLIER])
            .command_zone(P2, &[FLIER])
            .library(P0, &[names::PLAINS, names::PLAINS])
            .library(P1, &[names::PLAINS, names::PLAINS])
            .library(P2, &[names::PLAINS, names::PLAINS])
            .hand(P0, &[STRENGTH])
            .permanents(P0, &[Permanent::new(ERIETTE).tapped()])
            .battlefield(P0, &[names::PLAINS])
            .battlefield(P1, &[GROUND, names::GRIZZLY_BEARS])
            .actions(&[
                ENCHANT[0],
                ENCHANT[1],
                ENCHANT[2],
                advance_to(2, TurnStep::BeginningOfCombat),
                Player(P1).passes(),
                // Player 2 is the one player it can attack.
                Player(P1).attacks_with(GROUND),
                Player(P1).attacks_with(names::GRIZZLY_BEARS),
                Player(P1).deciding(DecisionKind::AttackTarget, 2),
                attacks(Player(P1), Player(P0)),
                advance_to(2, TurnStep::PostcombatMain),
                // Each opponent lost 1 life in turn 1's end step, which gained player 0 one.
                Player(P0).life(39),
                Player(P1).life(39),
                Player(P2).life(36),
            ]),
    ];

/// "X is the number of Auras you control": one on a land and one on an opponent's creature
/// count, and an opponent's Aura does not.
pub const EVERY_AURA_DRAINS: &[Scenario] = &[ENCHANTING
    .titled("Eriette drains for each Aura you control, whatever it enchants")
    .interaction(&[STRENGTH, names::WILD_GROWTH])
    .hand(P0, &[STRENGTH, names::WILD_GROWTH])
    .battlefield(P0, &[names::PLAINS, names::FOREST])
    .actions(&[
        ENCHANT[0],
        ENCHANT[1],
        ENCHANT[2],
        ME.casts(names::WILD_GROWTH),
        ME.targets(names::PLAINS),
        Resolve,
        advance_to(2, TurnStep::Upkeep),
        ME.life(22),
        THEM.life(18),
    ])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ERIETTE, YOUR_AURA_BARS),
    (ERIETTE, WALKERS_AND_BATTLES),
    (ERIETTE, ANOTHER_PLAYER),
    (ERIETTE, EVERY_AURA_DRAINS),
];
