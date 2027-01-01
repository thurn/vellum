//! Epic ([CR 702.50]): the copy made at each of its controller's upkeeps, the ban on casting, new
//! targets for the copy, a countered epic spell, and copies of the spell with and without epic.
//!
//! [CR 702.50]: https://yawgatog.com/resources/magic-rules/#R70250

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const SWARM: &str = names::ENDLESS_SWARM;
const FLAMES: &str = names::UNDYING_FLAMES;
const TORMENT: &str = names::NEVERENDING_TORMENT;
const DOMINION: &str = names::ETERNAL_DOMINION;
const TRICKSTER: &str = names::COSIS_TRICKSTER;
const SNAKE: &str = "Snake Token";
const ALARM: &str = names::RAISE_THE_ALARM;
const TWINCAST: &str = names::TWINCAST;
const CANCEL: &str = names::CANCEL;
const BEARS: &str = names::GRIZZLY_BEARS;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

pub const BY_CARD: &[(&str, &[Scenario])] = &[
    (SWARM, SWARMS),
    (FLAMES, UNDYING),
    (TORMENT, TORMENTS),
    (DOMINION, DOMINIONS),
];

const SWARMS: &[Scenario] = &[
    // CR 702.50a: "At the beginning of each of your upkeeps for the rest of the game, copy this
    // spell except for its epic ability." The amount is counted again as each copy resolves, and
    // nothing happens at an opponent's upkeep.
    Scenario::new("epic copies the spell at each of its controller's upkeeps and at no other")
        .hand(P0, &[SWARM, ISLAND])
        .battlefield(P0, &[FOREST; 8])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .actions(&[
            ME.casts(SWARM),
            Resolve,
            ME.controls(SNAKE, 1),
            advance_to(2, TurnStep::Upkeep),
            stack(0),
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            stack(1),
            Resolve,
            stack(0),
            ME.controls(SNAKE, 2),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(5, TurnStep::Upkeep),
            stack(1),
            Resolve,
            Resolve,
            // The Island and the card drawn on turn 3.
            ME.controls(SNAKE, 4),
            ME.has(Zone::Graveyard, SWARM, 1),
        ]),
    // See CR 707.10: a card spliced onto the spell is a decision made for it, which each copy has.
    Scenario::new("each copy of an epic spell has the text spliced onto it")
        .interaction(&[names::EVERDREAM])
        .hand(P0, &[SWARM, names::EVERDREAM])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
                ISLAND,
            ],
        )
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .actions(&[
            ME.casts(SWARM),
            ME.picks_up_to(names::EVERDREAM),
            Resolve,
            ME.controls(SNAKE, 1),
            ME.has_cards(Zone::Hand, 2),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            Resolve,
            ME.controls(SNAKE, 3),
            ME.has_cards(Zone::Hand, 3),
        ]),
    // CR 702.50b: "A player can’t cast spells once a spell with epic they control resolves". Two
    // Plains can pay for the instant, and the land can still be played.
    Scenario::new("a player whose epic spell resolved can play a land and can't cast a spell")
        .interaction(&[ALARM])
        .hand(P0, &[SWARM, ALARM, ISLAND])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, PLAINS, PLAINS,
            ],
        )
        .actions(&[
            ME.casts(SWARM),
            Resolve,
            ME.controls(SNAKE, 2),
            // To pass, or to play the land.
            ME.deciding(DecisionKind::Priority, 2),
            ME.plays(ISLAND),
            ME.controls(ISLAND, 1),
            ME.has(Zone::Hand, ALARM, 1),
        ]),
    // CR 702.50a: epic is two spell abilities, so a spell that never resolves does neither.
    Scenario::new("a countered epic spell makes no copy and stops no spell")
        .interaction(&[CANCEL, ALARM])
        .hand(P0, &[SWARM, ALARM])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, PLAINS, PLAINS,
            ],
        )
        .hand(P1, &[CANCEL])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .actions(&[
            ME.casts(SWARM),
            ME.passes(),
            THEM.casts(CANCEL),
            Resolve,
            ME.casts(ALARM),
            Resolve,
            advance_to(3, TurnStep::Upkeep),
            stack(0),
            ME.controls(SNAKE, 0),
        ]),
    // CR 707.10: a copy made while the spell is on the stack copies its epic ability too, so it
    // stops its own controller and copies itself at that player's upkeeps.
    Scenario::new("a copy of an epic spell on the stack has epic for its own controller")
        .interaction(&[TWINCAST])
        .hand(P0, &[SWARM, ISLAND])
        .battlefield(P0, &[FOREST; 8])
        .hand(P1, &[TWINCAST, ISLAND, ISLAND])
        .battlefield(P1, &[ISLAND, ISLAND])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .actions(&[
            ME.casts(SWARM),
            THEM.casts(TWINCAST),
            Resolve,
            Resolve,
            THEM.controls(SNAKE, 2),
            advance_to(2, TurnStep::Upkeep),
            ME.controls(SNAKE, 1),
            stack(1),
            Resolve,
            Resolve,
            THEM.controls(SNAKE, 4),
            ME.controls(SNAKE, 1),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            Resolve,
            ME.controls(SNAKE, 2),
        ]),
    // CR 702.50a: the upkeep copy has no epic, so neither has a copy of it (CR 707.10): its
    // controller may still cast spells, and nothing triggers at their next upkeep.
    Scenario::new("a copy of the upkeep copy has no epic")
        .interaction(&[TWINCAST, ALARM])
        .hand(P0, &[SWARM, ISLAND])
        .battlefield(P0, &[FOREST; 8])
        .hand(P1, &[TWINCAST, ALARM])
        .battlefield(P1, &[ISLAND, ISLAND, PLAINS, PLAINS])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .actions(&[
            ME.casts(SWARM),
            Resolve,
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.passes(),
            THEM.casts(TWINCAST),
            Resolve,
            Resolve,
            // Raise the Alarm and the card drawn on turn 2.
            THEM.controls(SNAKE, 2),
            Resolve,
            ME.controls(SNAKE, 2),
            ME.passes(),
            THEM.casts(ALARM),
            THEM.controls("Soldier Token", 2),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(4, TurnStep::Upkeep),
            stack(0),
        ]),
];

const UNDYING: &[Scenario] = &[
    // CR 702.50a: "If the spell has any targets, you may choose new targets for the copy." Each
    // copy starts from the target the spell had, not from the one the last copy was given.
    Scenario::new("each epic copy may keep the spell's target or take a new one")
        .hand(P0, &[FLAMES])
        .battlefield(P0, &[MOUNTAIN; 6])
        .library(P0, &[BEARS, BEARS, ISLAND, BEARS, BEARS, BEARS, BEARS])
        .library(P1, &[ISLAND; 6])
        .actions(&[
            ME.casts(FLAMES),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.targets_player(ME),
            Resolve,
            ME.life(18),
            THEM.life(18),
            advance_to(5, TurnStep::Upkeep),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            ME.life(18),
            THEM.life(16),
        ]),
];

const TORMENTS: &[Scenario] = &[
    // "Then that player shuffles" when X is 0 too, which Cosi's Trickster sees.
    Scenario::new("a search for no cards still shuffles the target's library")
        .interaction(&[TRICKSTER])
        .hand(P0, &[TORMENT])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, TRICKSTER])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(TORMENT),
            ME.targets_player(THEM),
            Resolve,
            THEM.has_cards(Zone::Library, 4),
            Resolve,
            ME.yes(),
            ME.counters(TRICKSTER, CounterKind::PlusOne, 1),
        ]),
];

const DOMINIONS: &[Scenario] = &[
    // CR 110.2a: the player told to put an object onto the battlefield controls it, and each
    // epic copy says so again.
    Scenario::new("what each search finds is its caster's to control")
        .hand(P0, &[DOMINION])
        .battlefield(P0, &[ISLAND; 10])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND, ISLAND, BEARS, ISLAND, ISLAND])
        .actions(&[
            ME.casts(DOMINION),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.controls(BEARS, 1),
            THEM.controls(BEARS, 0),
        ]),
];
