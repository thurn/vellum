//! An opponent's instruction to draw two or more cards becomes one card for them and one for the
//! permanent's controller, before any card is drawn ([CR 121.2a]). Two instructions to draw one
//! card are left alone.
//!
//! [CR 121.2a]: https://yawgatog.com/resources/magic-rules/#R1212a

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names;

const COLLECTOR: &str = names::ALMS_COLLECTOR;
const NEKUSAR: &str = names::NEKUSAR_THE_MINDRAZER;
const RIDDLER: &str = names::QUANTUM_RIDDLER;
const DIVINATION: &str = names::DIVINATION;
const SKEINS: &str = names::VISION_SKEINS;
const THINK: &str = names::THINK_TWICE;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const FOREST: &str = names::FOREST;

/// The opponent's main phase, with a spell that draws two cards in their hand.
const THEIRS: Scenario = Scenario::setup()
    .interaction(&[DIVINATION])
    .at(2, P1, TurnStep::PrecombatMain)
    .hand(P1, &[DIVINATION])
    .library(P0, &[PLAINS; 5])
    .library(P1, &[FOREST; 5]);

const COLLECTOR_SCENARIOS: &[Scenario] = &[
    THEIRS
        .titled("An opponent's draw of two is one card for each player")
        .battlefield(P0, &[COLLECTOR])
        .battlefield(P1, &[ISLAND; 3])
        .actions(&[
            THEM.casts(DIVINATION),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Its controller draws all of their own two cards")
        .interaction(&[DIVINATION])
        .battlefield(P0, &[COLLECTOR, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[DIVINATION])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[FOREST; 5])
        .actions(&[
            ME.casts(DIVINATION),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            THEM.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Two draws of one card are not replaced")
        .interaction(&[THINK])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[COLLECTOR])
        .battlefield(P1, &[ISLAND; 4])
        .hand(P1, &[THINK, THINK])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[FOREST; 5])
        .actions(&[
            THEM.casts(THINK),
            Resolve,
            THEM.casts(THINK),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            THEM.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("With one on each side both players told to draw two still draw two")
        .interaction(&[SKEINS])
        .battlefield(P0, &[COLLECTOR, ISLAND, ISLAND])
        .battlefield(P1, &[COLLECTOR])
        .hand(P0, &[SKEINS])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[FOREST; 5])
        .actions(&[
            ME.casts(SKEINS),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            THEM.has_cards(Zone::Hand, 2),
        ]),
    THEIRS
        .titled("Doubling the one card left does not have it replaced again")
        .interaction(&[DIVINATION, names::THOUGHT_REFLECTION])
        .battlefield(P0, &[COLLECTOR])
        .battlefield(P1, &[names::THOUGHT_REFLECTION, ISLAND, ISLAND, ISLAND])
        .actions(&[
            THEM.casts(DIVINATION),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 2),
        ]),
    THEIRS
        .titled("The drawing player adds a card before the draw is split")
        .interaction(&[DIVINATION, RIDDLER])
        .battlefield(P0, &[COLLECTOR])
        .battlefield(P1, &[RIDDLER, ISLAND, ISLAND, ISLAND])
        .actions(&[
            THEM.casts(DIVINATION),
            Resolve,
            THEM.chooses(DecisionKind::ChooseObject, RIDDLER),
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 1),
        ]),
    THEIRS
        .titled("The drawing player adds a card after the draw is split")
        .interaction(&[DIVINATION, RIDDLER])
        .battlefield(P0, &[COLLECTOR])
        .battlefield(P1, &[RIDDLER, ISLAND, ISLAND, ISLAND])
        .actions(&[
            THEM.casts(DIVINATION),
            Resolve,
            THEM.chooses(DecisionKind::ChooseObject, COLLECTOR),
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 2),
        ]),
    THEIRS
        .titled("The controller's own replacement adds to the card they gain")
        .interaction(&[DIVINATION, RIDDLER])
        .battlefield(P0, &[COLLECTOR, RIDDLER])
        .battlefield(P1, &[ISLAND; 3])
        .actions(&[
            THEM.casts(DIVINATION),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            THEM.has_cards(Zone::Hand, 1),
        ]),
    POD.titled("The drawing player chooses which of two opponents draws")
        .interaction(&[ADELINE, URZA, REKI, DIVINATION])
        .battlefield(P0, &[ISLAND; 3])
        .battlefield(P1, &[COLLECTOR])
        .battlefield(P2, &[COLLECTOR])
        .hand(P0, &[DIVINATION])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[FOREST; 5])
        .library(P2, &[ISLAND; 5])
        .actions(&[
            Player(P0).casts(DIVINATION),
            Resolve,
            Player(P0).chooses(DecisionKind::ChooseObject, COLLECTOR),
            Player(P0).has_cards(Zone::Hand, 1),
            Player(P1).has_cards(Zone::Hand, 1),
            Player(P2).has_cards(Zone::Hand, 0),
        ]),
    POD.titled("Each opponent's instruction to draw two is split apart")
        .interaction(&[ADELINE, URZA, REKI, SKEINS])
        .battlefield(P0, &[COLLECTOR, ISLAND, ISLAND])
        .hand(P0, &[SKEINS])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[FOREST; 5])
        .library(P2, &[ISLAND; 5])
        .actions(&[
            Player(P0).casts(SKEINS),
            Resolve,
            Player(P0).has_cards(Zone::Hand, 4),
            Player(P1).has_cards(Zone::Hand, 1),
            Player(P2).has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("From a shared library the active player takes the first of the two cards")
        .interaction(&[DIVINATION])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[COLLECTOR])
        .battlefield(P1, &[ISLAND; 3])
        .hand(P1, &[DIVINATION])
        .shared_library(&[PLAINS, FOREST, ISLAND])
        .actions(&[
            THEM.casts(DIVINATION),
            Resolve,
            THEM.has(Zone::Hand, PLAINS, 1),
            ME.has(Zone::Hand, FOREST, 1),
            ME.has_cards(Zone::Library, 1),
        ]),
    Scenario::new("From a shared library two draws of two become three cards and one")
        .interaction(&[SKEINS])
        .battlefield(P0, &[COLLECTOR, ISLAND, ISLAND])
        .hand(P0, &[SKEINS])
        .shared_library(&[PLAINS, FOREST, PLAINS, PLAINS, ISLAND])
        .actions(&[
            ME.casts(SKEINS),
            Resolve,
            ME.has(Zone::Hand, PLAINS, 3),
            THEM.has(Zone::Hand, FOREST, 1),
            ME.has_cards(Zone::Library, 1),
        ]),
    Scenario::new(
        "From a shared library a number of cards a player says to draw is one instruction",
    )
    .interaction(&[names::TEMPORARY_TRUCE])
    .battlefield(P0, &[PLAINS, PLAINS])
    .battlefield(P1, &[COLLECTOR])
    .hand(P0, &[names::TEMPORARY_TRUCE])
    .shared_library(&[PLAINS, FOREST, ISLAND])
    .actions(&[
        ME.casts(names::TEMPORARY_TRUCE),
        Resolve,
        ME.chooses_number(2),
        THEM.chooses_number(0),
        ME.has(Zone::Hand, PLAINS, 1),
        THEM.has(Zone::Hand, FOREST, 1),
        ME.has_cards(Zone::Library, 1),
    ]),
];

const NEKUSAR_SCENARIOS: &[Scenario] = &[
    Scenario::new("The card drawn for a draw step and the additional one are separate draws")
        .interaction(&[COLLECTOR])
        .at(2, P1, TurnStep::Upkeep)
        .battlefield(P0, &[NEKUSAR, COLLECTOR])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[FOREST; 5])
        .actions(&[
            ME.chooses(DecisionKind::TriggerOrder, NEKUSAR),
            Resolve,
            Resolve,
            Resolve,
            stack(0),
            ME.has_cards(Zone::Hand, 0),
            THEM.has_cards(Zone::Hand, 2),
            THEM.life(18),
        ]),
    Scenario::new("An opponent takes damage for the card their own Collector gives them")
        .interaction(&[COLLECTOR, DIVINATION])
        .battlefield(P0, &[NEKUSAR, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[COLLECTOR])
        .hand(P0, &[DIVINATION])
        .library(P0, &[PLAINS; 5])
        .library(P1, &[FOREST; 5])
        .actions(&[
            ME.casts(DIVINATION),
            Resolve,
            Resolve,
            stack(0),
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 1),
            THEM.life(19),
            ME.life(20),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (COLLECTOR, COLLECTOR_SCENARIOS),
    (NEKUSAR, NEKUSAR_SCENARIOS),
];
