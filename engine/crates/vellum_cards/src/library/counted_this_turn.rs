//! How many different creatures of a kind a player attacked with this turn ([CR 508.1k]), what a
//! player put a counter on ([CR 122.6]), and what entered besides the permanent that asks
//! ([CR 400.7]).
//!
//! [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
//! [CR 508.1k]: https://yawgatog.com/resources/magic-rules/#R5081k

use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

/// A 2/2 Merfolk: Merfolk its controller controls get +1/+0 while they attacked with three or more
/// Merfolk this turn.
const NAVIGATOR: &str = names::DEEPWAY_NAVIGATOR;
/// "At the beginning of each end step, if you put a counter on a creature this turn, this
/// enchantment deals 2 damage to each opponent."
const TARFIRE: &str = names::LASTING_TARFIRE;
/// A 3/5 with +2/+0 as long as another creature entered under its controller's control this turn.
const OUTRIDER: &str = names::BRISTLEBANE_OUTRIDER;

/// A 1/1 and a 2/1 Merfolk, and a 2/2 that is every creature type.
const PEARL: &str = names::MERFOLK_OF_THE_PEARL_TRIDENT;
const CORAL: &str = names::CORAL_MERFOLK;
const CHANGELING: &str = names::WOODLAND_CHANGELING;
/// A 2/2 that is no Merfolk.
const BEARS: &str = props::GREEN_CREATURE.card;
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
/// Puts a -1/-1 counter on a creature.
const SCAR: &str = names::SCAR;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;

/// "As long as you attacked with three or more Merfolk this turn".
const ATTACKED: &[Scenario] = &[
    Scenario::new("a changeling is the third Merfolk, and the next turn begins with none")
        .battlefield(P0, &[NAVIGATOR, PEARL, CHANGELING, CORAL])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(NAVIGATOR),
            ME.attacks_with(PEARL),
            ME.attacks_with(CHANGELING),
            ME.done_attacking(),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.pt(NAVIGATOR, 3, 2),
            ME.pt(PEARL, 2, 1),
            ME.pt(CHANGELING, 3, 2),
            ME.pt(CORAL, 3, 1),
            advance_to(2, TurnStep::Upkeep),
            ME.pt(NAVIGATOR, 2, 2),
            ME.pt(CORAL, 2, 1),
        ]),
    Scenario::new("two Merfolk and a creature that is none are not three")
        .battlefield(P0, &[NAVIGATOR, PEARL, BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(NAVIGATOR),
            ME.attacks_with(PEARL),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.pt(NAVIGATOR, 2, 2),
            ME.pt(PEARL, 1, 1),
        ]),
    Scenario::new("the same two Merfolk that attack in two combats are two")
        .interaction(&[ASSAULT])
        .battlefield(
            P0,
            &[
                NAVIGATOR, PEARL, CORAL, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[ASSAULT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(PEARL),
            ME.attacks_with(CORAL),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(PEARL),
            ME.attacks_with(CORAL),
            ME.done_attacking(),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.pt(PEARL, 1, 1),
            ME.pt(NAVIGATOR, 2, 2),
        ]),
    Scenario::new("a third Merfolk that attacks in the second combat makes three")
        .interaction(&[ASSAULT])
        .battlefield(
            P0,
            &[
                NAVIGATOR, PEARL, CORAL, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[ASSAULT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(PEARL),
            ME.attacks_with(CORAL),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.pt(PEARL, 1, 1),
            ME.casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(NAVIGATOR),
            ME.done_attacking(),
            advance_to(1, TurnStep::DeclareAttackers),
            ME.pt(PEARL, 2, 1),
            ME.pt(NAVIGATOR, 3, 2),
        ]),
    Scenario::new("a Merfolk that has left the battlefield still attacked")
        .interaction(&[SWORDS])
        .battlefield(P0, &[PEARL, CORAL, CHANGELING, PLAINS, PLAINS, ISLAND])
        .hand(P0, &[SWORDS, NAVIGATOR])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(PEARL),
            ME.attacks_with(CORAL),
            ME.attacks_with(CHANGELING),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(SWORDS),
            ME.targets(CHANGELING),
            Resolve,
            ME.casts(NAVIGATOR),
            Resolve,
            Resolve,
            ME.tapped(PEARL, 0),
            ME.pt(PEARL, 2, 1),
            ME.pt(NAVIGATOR, 3, 2),
        ]),
];

/// "If you put a counter on a creature this turn".
const PUT: &[Scenario] = &[
    Scenario::new("a counter you put on an opponent's creature counts, and only that turn")
        .interaction(&[SCAR])
        .battlefield(P0, &[TARFIRE, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[SCAR])
        .library(P0, &[MOUNTAIN; 3])
        .library(P1, &[MOUNTAIN; 3])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            ME.casts(SCAR),
            Resolve,
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            THEM.life(18),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(2, TurnStep::End),
            stack(0),
            THEM.life(18),
        ]),
    Scenario::new("the creature the counter killed still had it put on it")
        .interaction(&[SCAR])
        .battlefield(P0, &[TARFIRE, MOUNTAIN])
        .battlefield(P1, &[PEARL])
        .hand(P0, &[SCAR])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            ME.casts(SCAR),
            Resolve,
            THEM.controls(PEARL, 0),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            THEM.life(18),
        ]),
    Scenario::new("a counter an opponent puts on your creature is not one you put")
        .interaction(&[SCAR])
        .battlefield(P0, &[TARFIRE, BEARS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SCAR])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            ME.passes(),
            // Nobody can respond, so it resolves at once.
            THEM.casts(SCAR),
            ME.pt(BEARS, 1, 1),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            stack(0),
            THEM.life(20),
        ]),
];

/// "As long as another creature entered the battlefield under your control this turn".
const ENTERED: &[Scenario] =
    &[
        Scenario::new("the creature that returns is a new one, and the one it was is another")
            .interaction(&[CLOUDSHIFT])
            .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, PLAINS])
            .hand(P0, &[OUTRIDER, CLOUDSHIFT])
            .actions(&[
                advance_to(1, TurnStep::PrecombatMain),
                ME.casts(OUTRIDER),
                Resolve,
                ME.pt(OUTRIDER, 3, 5),
                ME.casts(CLOUDSHIFT),
                Resolve,
                ME.pt(OUTRIDER, 5, 5),
                advance_to(2, TurnStep::Upkeep),
                ME.pt(OUTRIDER, 3, 5),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(NAVIGATOR, ATTACKED), (TARFIRE, PUT), (OUTRIDER, ENTERED)];
