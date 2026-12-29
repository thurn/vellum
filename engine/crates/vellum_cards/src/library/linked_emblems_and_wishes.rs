//! Scenarios for an ability a card has while it is in exile that watches lands enter, an emblem that
//! speaks of the cards exiled with the planeswalker that gave it ([CR 607.2a]), a choice of tokens
//! with different names ([CR 201.2b]), a number chosen at random, and a card brought from outside the
//! game onto a library ([CR 400.11b]).
//!
//! [CR 201.2b]: https://yawgatog.com/resources/magic-rules/#R2012b
//! [CR 400.11b]: https://yawgatog.com/resources/magic-rules/#R40011b
//! [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a

use vellum_card::{CounterKind, FaceIx, Zone};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const COSIMA: &str = names::COSIMA_GOD_OF_THE_VOYAGE;
const VALKI: &str = names::VALKI_GOD_OF_LIES;
const KEEL: &str = "The Omenkeel";
const TIBALT: &str = "Tibalt, Cosmic Impostor";
const BRETAGARD: &str = names::BATTLE_FOR_BRETAGARD;
const WARNING: &str = names::THE_RAVENS_WARNING;
const TRICKERY: &str = names::TIBALTS_TRICKERY;
const BOLT: &str = names::LIGHTNING_BOLT;
const VINDICATE: &str = names::VINDICATE;
const VEGETATION: &str = names::EXPLOSIVE_VEGETATION;
const ORNITHOPTER: &str = names::ORNITHOPTER;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const HUMAN: &str = "Human Warrior Token";
const ELF: &str = "Elf Warrior Token";

/// Cosima exiled in the first upkeep of its controller's second turn.
const VOYAGE: Scenario = Scenario::setup()
    .at(2, P1, TurnStep::PrecombatMain)
    .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
    .library(P1, &[ISLAND, ISLAND, ISLAND]);

const IN_EXILE: &[Scenario] = &[
    VOYAGE
        .titled("Cosima returns with a counter for each land that let it stay")
        .battlefield(P0, &[COSIMA])
        .hand(P0, &[FOREST, FOREST])
        .hand(P1, &[SWAMP])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, COSIMA, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(FOREST),
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, COSIMA, 1),
            // An opponent's land is no land its owner controls.
            advance_to(4, TurnStep::PrecombatMain),
            THEM.plays(SWAMP),
            stack(0),
            advance_to(5, TurnStep::PrecombatMain),
            ME.has_cards(Zone::Hand, 3),
            ME.plays(FOREST),
            Resolve,
            ME.no(),
            ME.controls(COSIMA, 1),
            ME.counters(COSIMA, CounterKind::PlusOne, 1),
            ME.has_cards(Zone::Hand, 3),
        ]),
    // CR 603.4: "If the ability triggers, it checks the stated condition again as it resolves."
    VOYAGE
        .titled("The second of two land triggers finds Cosima gone from exile")
        .interaction(&[VEGETATION])
        .battlefield(P0, &[COSIMA, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[VEGETATION, ISLAND])
        .library(P0, &[ISLAND, ISLAND, PLAINS, SWAMP, ISLAND, ISLAND])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.plays(ISLAND),
            Resolve,
            ME.yes(),
            ME.casts(VEGETATION),
            Resolve,
            ME.picks_up_to(PLAINS),
            ME.picks_up_to(SWAMP),
            ME.chooses(DecisionKind::TriggerOrder, COSIMA),
            stack(2),
            Resolve,
            ME.no(),
            ME.counters(COSIMA, CounterKind::PlusOne, 1),
            ME.has_cards(Zone::Hand, 2),
            Resolve,
            stack(0),
            ME.has_cards(Zone::Hand, 2),
            ME.counters(COSIMA, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("The Omenkeel lets a land it exiled be played")
        .interaction(&[BOLT])
        .battlefield(P0, &[ISLAND, ISLAND])
        .permanents(P0, &[Permanent::new(names::WIND_DRAKE).sick()])
        .hand(P0, &[COSIMA])
        .library(P0, &[SWAMP, SWAMP])
        .library(P1, &[ISLAND, BOLT, FOREST, PLAINS, ISLAND])
        .actions(&[
            ME.casts_face(COSIMA, FaceIx::BACK),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.activates(KEEL, 1),
            ME.attacks_with(KEEL),
            advance_to(3, TurnStep::CombatDamage),
            Resolve,
            THEM.life(17),
            THEM.has_cards(Zone::Exile, 3),
            advance_to(3, TurnStep::PostcombatMain),
            ME.plays(FOREST),
            ME.controls(FOREST, 1),
        ]),
];

const TIBALT_LANDS: Scenario = Scenario::setup()
    .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, MOUNTAIN])
    .hand(P0, &[VALKI]);

const OF_THE_GIVER: &[Scenario] = &[
    TIBALT_LANDS
        .titled("Tibalt's emblem plays the card of an opponent with mana of any color")
        .interaction(&[BOLT])
        .battlefield(
            P0,
            &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, MOUNTAIN],
        )
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[BOLT, ISLAND])
        .actions(&[
            ME.casts_face(VALKI, FaceIx::BACK),
            Resolve,
            ME.activates(TIBALT, 1),
            Resolve,
            ME.has_loyalty(TIBALT, 7),
            THEM.has(Zone::Exile, BOLT, 1),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            // The land exiled from the player's own library is played as the turn's land.
            ME.plays(ISLAND),
            ME.controls(ISLAND, 1),
        ]),
    // The ruling of 2021-02-05: "even after that Tibalt leaves the battlefield".
    TIBALT_LANDS
        .titled("Tibalt's emblem still plays the card once Tibalt is gone")
        .interaction(&[VINDICATE])
        .battlefield(
            P0,
            &[
                SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, PLAINS, MOUNTAIN,
                SWAMP,
            ],
        )
        .hand(P0, &[VALKI, VINDICATE])
        .library(P0, &[SWAMP, SWAMP])
        .library(P1, &[ORNITHOPTER, ISLAND])
        .actions(&[
            ME.casts_face(VALKI, FaceIx::BACK),
            Resolve,
            ME.activates(TIBALT, 1),
            Resolve,
            ME.casts(VINDICATE),
            ME.targets(TIBALT),
            Resolve,
            ME.controls(TIBALT, 0),
            ME.casts(ORNITHOPTER),
            Resolve,
            ME.controls(ORNITHOPTER, 1),
        ]),
    TIBALT_LANDS
        .titled("What Tibalt's ability exiles after he left is exiled with him")
        .interaction(&[BOLT])
        .battlefield(P1, &[ORNITHOPTER, MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts_face(VALKI, FaceIx::BACK),
            Resolve,
            ME.activates(TIBALT, 2),
            stack(1),
            THEM.casts(BOLT),
            THEM.targets(TIBALT),
            // Nobody can respond to the spell, so it has resolved, and the ability has not.
            stack(1),
            ME.controls(TIBALT, 0),
            THEM.controls(ORNITHOPTER, 1),
            Resolve,
            THEM.has(Zone::Exile, ORNITHOPTER, 1),
            ME.casts(ORNITHOPTER),
            Resolve,
            ME.controls(ORNITHOPTER, 1),
        ]),
];

const DIFFERENT_NAMES: &[Scenario] =
    &[
        Scenario::new("Battle for Bretagard copies one token of each name")
            .at(2, P1, TurnStep::PrecombatMain)
            .permanents(
                P0,
                &[
                    Permanent::new(BRETAGARD).counters(CounterKind::Lore, 2),
                    Permanent::token(HUMAN),
                    Permanent::token(HUMAN),
                    Permanent::token(ELF),
                ],
            )
            .library(P0, &[ISLAND, ISLAND])
            .library(P1, &[ISLAND, ISLAND])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.picks_up_to(HUMAN),
                // The other Human Warrior has the same name, so the Elf Warrior and the end of the
                // choice are what is left.
                ME.deciding(DecisionKind::ChooseUpTo, 2),
                ME.picks_up_to(ELF),
                ME.controls(HUMAN, 3),
                ME.controls(ELF, 2),
                ME.controls(BRETAGARD, 0),
            ]),
    ];

const FROM_OUTSIDE: &[Scenario] = &[
    Scenario::new("The Raven's Warning puts a card from outside the game on the library")
        .interaction(&[BOLT])
        .permanents(
            P0,
            &[Permanent::new(WARNING).counters(CounterKind::Lore, 2)],
        )
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .sideboard(P0, &[BOLT])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.picks_up_to(BOLT),
            ME.library_top(&[BOLT, ISLAND]),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("The Raven's Warning draws once for all the fliers that connect")
        .interaction(&[names::STORM_CROW])
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(WARNING).counters(CounterKind::Lore, 1),
                Permanent::new(names::STORM_CROW),
                Permanent::new(names::WIND_DRAKE),
            ],
        )
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(names::STORM_CROW),
            ME.attacks_with(names::WIND_DRAKE),
            advance_to(3, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            THEM.life(17),
            ME.has_cards(Zone::Hand, 2),
        ]),
];

const AT_RANDOM: &[Scenario] = &[
    // Whichever number is chosen, the lands on top are milled or exiled, and the Lightning Bolt
    // under them has the name of the countered spell.
    Scenario::new("Tibalt's Trickery passes over a card with the name of the spell")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BOLT, TRICKERY])
        .library(P0, &[ISLAND, ISLAND, ISLAND, BOLT, ORNITHOPTER, FOREST])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(TRICKERY),
            Resolve,
            ME.has(Zone::Exile, BOLT, 1),
            ME.chooses(DecisionKind::CastOffer, ORNITHOPTER),
            ME.has(Zone::Library, BOLT, 1),
            ME.has_cards(Zone::Exile, 0),
            Resolve,
            ME.controls(ORNITHOPTER, 1),
            THEM.life(20),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (COSIMA, IN_EXILE),
    (VALKI, OF_THE_GIVER),
    (BRETAGARD, DIFFERENT_NAMES),
    (WARNING, FROM_OUTSIDE),
    (TRICKERY, AT_RANDOM),
];
