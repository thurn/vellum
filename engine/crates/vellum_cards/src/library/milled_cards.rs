//! Triggers on milled cards ([`vellum_card::Trigger::mills`]): "whenever a player mills a nonland
//! card", once for each card, and "whenever one or more nonland cards are milled", once for all
//! that the players of one instruction mill ([CR 603.2c]): "An ability triggers only once each
//! time its trigger event occurs. However, it can trigger repeatedly if one event contains
//! multiple occurrences."
//!
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c

use vellum_card::CounterKind::PlusOne;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{GameFormat, P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, stack};

use crate::{names, props};

const GLOWING_ONE: &str = names::GLOWING_ONE;
const RADROACH: &str = names::INFESTING_RADROACH;
const QUEEN: &str = names::MIRELURK_QUEEN;
const SCORCHBEAST: &str = names::SCREECHING_SCORCHBEAST;
const MOTHMAN: &str = names::THE_WISE_MOTHMAN;
/// "Target player mills five cards." {U}
const TOME_SCOUR: &str = names::TOME_SCOUR;
/// "{3}: Each player mills two cards."
const WHETSTONE: &str = names::WHETSTONE;
/// "If a card or token would be put into a graveyard from anywhere, exile it instead."
const PEACE: &str = names::REST_IN_PEACE;
/// "Surveil 1. Draw a card." {U}
const CONSIDER: &str = names::CONSIDER;
/// "Untap target permanent and gain control of it until end of turn." {3}{R}{R}
const SEIZING: &str = names::WORD_OF_SEIZING;
const MOUNTAIN: &str = names::MOUNTAIN;
/// "Destroy target creature." {1}{B}{B}
const MURDER: &str = names::MURDER;
const SWAMP: &str = names::SWAMP;
const BEARS: &str = props::GREEN_CREATURE.card;
const VANILLA: &str = props::VANILLA.card;
const ISLAND: &str = names::ISLAND;
const TOKEN: &str = "Zombie Mutant Token";

const EACH_NONLAND_CARD: &[Scenario] = &[
    Scenario::new("Glowing One gains 1 life for each of two nonland cards milled with three lands")
        .interaction(&[TOME_SCOUR])
        .battlefield(P0, &[GLOWING_ONE, ISLAND])
        .hand(P0, &[TOME_SCOUR])
        .library(P1, &[BEARS, ISLAND, VANILLA, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(TOME_SCOUR),
            ME.targets_player(THEM),
            Resolve,
            stack(2),
            Resolve,
            ME.life(21),
            Resolve,
            ME.life(22),
            THEM.life(20),
            THEM.has_cards(Zone::Graveyard, 5),
        ]),
    Scenario::new("Glowing One counts nonland cards that Rest in Peace exiles as they are milled")
        .interaction(&[TOME_SCOUR, PEACE])
        .battlefield(P0, &[GLOWING_ONE, PEACE, ISLAND])
        .hand(P0, &[TOME_SCOUR])
        .library(P1, &[BEARS, ISLAND, VANILLA, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(TOME_SCOUR),
            ME.targets_player(THEM),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.life(22),
            THEM.has_cards(Zone::Graveyard, 0),
            THEM.has_cards(Zone::Exile, 5),
        ]),
    Scenario::new("a nonland card put into a graveyard by surveil is not milled")
        .interaction(&[CONSIDER])
        .battlefield(P0, &[GLOWING_ONE, ISLAND])
        .hand(P0, &[CONSIDER])
        .library(P0, &[BEARS, ISLAND, ISLAND])
        .actions(&[
            ME.casts(CONSIDER),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.has(Zone::Graveyard, BEARS, 1),
            stack(0),
            ME.life(20),
        ]),
];

const FROM_THE_GRAVEYARD: &[Scenario] = &[
    Scenario::new("Infesting Radroach milled together with an opponent's nonland card returns")
        .interaction(&[WHETSTONE])
        .battlefield(P0, &[WHETSTONE, ISLAND, ISLAND, ISLAND])
        .library(P0, &[RADROACH, ISLAND, ISLAND])
        .library(P1, &[BEARS, ISLAND, ISLAND])
        .actions(&[
            ME.activates(WHETSTONE, 0),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.has(Zone::Hand, RADROACH, 1),
        ]),
    // The opponent's nonland card is moved first, in turn order, but all the cards are milled at
    // once.
    Scenario::new("Infesting Radroach returns when the opponent is the first of the two to mill")
        .interaction(&[WHETSTONE])
        .battlefield(P0, &[WHETSTONE, ISLAND, ISLAND, ISLAND])
        .library(P0, &[BEARS, ISLAND, ISLAND])
        .library(P1, &[RADROACH, ISLAND, ISLAND])
        .actions(&[
            ME.activates(WHETSTONE, 0),
            Resolve,
            stack(1),
            Resolve,
            THEM.yes(),
            THEM.has(Zone::Hand, RADROACH, 1),
        ]),
    Scenario::new("Infesting Radroach ignores its owner's mill and works only in the graveyard")
        .interaction(&[WHETSTONE])
        .battlefield(P0, &[WHETSTONE, RADROACH, ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[RADROACH])
        .library(P0, &[BEARS, BEARS, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(WHETSTONE, 0),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, RADROACH, 1),
        ]),
];

const ONCE_EACH_TURN: &[Scenario] =
    &[
        Scenario::new(
            "Mirelurk Queen triggers for the first mill of a turn and not for the second",
        )
        .interaction(&[WHETSTONE])
        .battlefield(
            P0,
            &[
                QUEEN, WHETSTONE, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .library(P0, &[ISLAND; 6])
        .library(P1, &[BEARS, BEARS, BEARS, BEARS, ISLAND])
        .actions(&[
            ME.activates(WHETSTONE, 0),
            Resolve,
            stack(1),
            Resolve,
            ME.counters(QUEEN, PlusOne, 1),
            ME.has_cards(Zone::Hand, 1),
            ME.activates(WHETSTONE, 0),
            Resolve,
            stack(0),
            ME.counters(QUEEN, PlusOne, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    ];

const ONCE_ACCEPTED: &[Scenario] = &[
    Scenario::new("Screeching Scorchbeast counts both players' nonland cards in one trigger")
        .interaction(&[WHETSTONE])
        .battlefield(P0, &[SCORCHBEAST, WHETSTONE, ISLAND, ISLAND, ISLAND])
        .library(P0, &[BEARS, ISLAND, ISLAND])
        .library(P1, &[BEARS, VANILLA, ISLAND])
        .actions(&[
            ME.activates(WHETSTONE, 0),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.controls(TOKEN, 3),
            ME.token_pt(TOKEN, 2, 2),
        ]),
    Scenario::new("Screeching Scorchbeast declined triggers again, and accepted does not")
        .interaction(&[WHETSTONE])
        .battlefield(
            P0,
            &[
                SCORCHBEAST,
                WHETSTONE,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .library(P0, &[ISLAND; 7])
        .library(P1, &[BEARS, BEARS, BEARS, ISLAND, BEARS, BEARS, ISLAND])
        .actions(&[
            ME.activates(WHETSTONE, 0),
            Resolve,
            Resolve,
            ME.no(),
            ME.controls(TOKEN, 0),
            ME.activates(WHETSTONE, 0),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.controls(TOKEN, 1),
            ME.activates(WHETSTONE, 0),
            Resolve,
            stack(0),
            ME.controls(TOKEN, 1),
        ]),
    Scenario::new("two opponents who mill together make Screeching Scorchbeast trigger once")
        .interaction(&[WHETSTONE])
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[VANILLA])
        .command_zone(P1, &[VANILLA])
        .command_zone(P2, &[VANILLA])
        .battlefield(P0, &[SCORCHBEAST, WHETSTONE, ISLAND, ISLAND, ISLAND])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[BEARS, ISLAND, ISLAND])
        .library(P2, &[BEARS, BEARS, ISLAND])
        .actions(&[
            Player(P0).activates(WHETSTONE, 0),
            Resolve,
            stack(1),
            Resolve,
            Player(P0).yes(),
            Player(P0).controls(TOKEN, 3),
        ]),
    Scenario::new(
        "two triggers of a destroyed Screeching Scorchbeast make tokens once between them",
    )
    .interaction(&[WHETSTONE, MURDER])
    .hand(P0, &[MURDER])
    .battlefield(
        P0,
        &[
            SCORCHBEAST,
            WHETSTONE,
            SWAMP,
            SWAMP,
            SWAMP,
            SWAMP,
            SWAMP,
            SWAMP,
            SWAMP,
            SWAMP,
            SWAMP,
        ],
    )
    .library(P0, &[ISLAND; 6])
    .library(P1, &[BEARS, ISLAND, BEARS, BEARS, ISLAND])
    .actions(&[
        ME.activates(WHETSTONE, 0),
        Resolve,
        stack(1),
        ME.activates(WHETSTONE, 0),
        Resolve,
        stack(2),
        ME.casts(MURDER),
        Resolve,
        ME.has(Zone::Graveyard, SCORCHBEAST, 1),
        // The second trigger resolves first, for the two cards of the second mill.
        Resolve,
        ME.yes(),
        ME.controls(TOKEN, 2),
        Resolve,
        stack(0),
        ME.controls(TOKEN, 2),
    ]),
    Scenario::new("a player who gains control of a used Screeching Scorchbeast may use it too")
        .interaction(&[WHETSTONE, SEIZING])
        .battlefield(
            P0,
            &[
                SCORCHBEAST,
                WHETSTONE,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .hand(P1, &[SEIZING])
        .battlefield(P1, &[MOUNTAIN; 5])
        .library(P0, &[ISLAND; 8])
        .library(P1, &[BEARS, ISLAND, BEARS, BEARS, BEARS, BEARS, ISLAND])
        .actions(&[
            ME.activates(WHETSTONE, 0),
            Resolve,
            Resolve,
            ME.yes(),
            ME.controls(TOKEN, 1),
            ME.activates(WHETSTONE, 0),
            ME.passes(),
            THEM.casts(SEIZING),
            // Nobody can respond to split second, so it resolves at once.
            THEM.targets(SCORCHBEAST),
            THEM.controls(SCORCHBEAST, 1),
            Resolve,
            stack(1),
            Resolve,
            THEM.yes(),
            THEM.controls(TOKEN, 2),
            // Now its new controller has taken the action as well.
            ME.activates(WHETSTONE, 0),
            Resolve,
            stack(0),
            ME.controls(TOKEN, 1),
            THEM.controls(TOKEN, 2),
        ]),
    Scenario::new("each player takes the action once for a Screeching Scorchbeast that left")
        .interaction(&[WHETSTONE, SEIZING, MURDER])
        .hand(P0, &[MURDER])
        .battlefield(
            P0,
            &[
                SCORCHBEAST,
                WHETSTONE,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
            ],
        )
        .hand(P1, &[SEIZING])
        .battlefield(P1, &[MOUNTAIN; 5])
        .library(P0, &[ISLAND; 10])
        .library(
            P1,
            &[
                BEARS, ISLAND, BEARS, BEARS, ISLAND, ISLAND, BEARS, ISLAND, ISLAND,
            ],
        )
        .actions(&[
            ME.activates(WHETSTONE, 0),
            Resolve,
            ME.activates(WHETSTONE, 0),
            Resolve,
            stack(2),
            Resolve,
            ME.yes(),
            ME.controls(TOKEN, 2),
            ME.activates(WHETSTONE, 0),
            ME.activates(WHETSTONE, 0),
            ME.passes(),
            THEM.casts(SEIZING),
            // Nobody can respond to split second, so it resolves at once.
            THEM.targets(SCORCHBEAST),
            // The mill of two lands, and then the one that makes the ability trigger.
            Resolve,
            Resolve,
            stack(2),
            ME.casts(MURDER),
            ME.targets(SCORCHBEAST),
            Resolve,
            // The new controller's trigger, and then the first player's, whose action is taken.
            Resolve,
            THEM.yes(),
            THEM.controls(TOKEN, 1),
            Resolve,
            stack(0),
            ME.controls(TOKEN, 2),
            THEM.controls(TOKEN, 1),
        ]),
];

const TARGETS_FOR_EACH: &[Scenario] = &[
    Scenario::new("The Wise Mothman puts counters on two targets for two nonland cards milled")
        .interaction(&[TOME_SCOUR])
        .battlefield(P0, &[MOTHMAN, VANILLA, ISLAND])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[TOME_SCOUR])
        .library(P1, &[BEARS, ISLAND, VANILLA, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(TOME_SCOUR),
            ME.targets_player(THEM),
            Resolve,
            ME.target_count(2),
            ME.targets(MOTHMAN),
            ME.targets(VANILLA),
            stack(1),
            Resolve,
            ME.counters(MOTHMAN, PlusOne, 1),
            ME.counters(VANILLA, PlusOne, 1),
            THEM.counters(BEARS, PlusOne, 0),
        ]),
    Scenario::new("The Wise Mothman's trigger may have no target")
        .interaction(&[TOME_SCOUR])
        .battlefield(P0, &[MOTHMAN, ISLAND])
        .hand(P0, &[TOME_SCOUR])
        .library(P1, &[BEARS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(TOME_SCOUR),
            ME.targets_player(THEM),
            Resolve,
            ME.target_count(0),
            Resolve,
            ME.counters(MOTHMAN, PlusOne, 0),
        ]),
    Scenario::new("The Wise Mothman does not trigger when only lands are milled")
        .interaction(&[TOME_SCOUR])
        .battlefield(P0, &[MOTHMAN, ISLAND])
        .hand(P0, &[TOME_SCOUR])
        .library(P1, &[ISLAND; 6])
        .actions(&[
            ME.casts(TOME_SCOUR),
            ME.targets_player(THEM),
            Resolve,
            stack(0),
            ME.counters(MOTHMAN, PlusOne, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GLOWING_ONE, EACH_NONLAND_CARD),
    (RADROACH, FROM_THE_GRAVEYARD),
    (QUEEN, ONCE_EACH_TURN),
    (SCORCHBEAST, ONCE_ACCEPTED),
    (MOTHMAN, TARGETS_FOR_EACH),
];
