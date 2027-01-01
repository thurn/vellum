//! Effects that read what a spell targets or ask an opponent for part of the answer: a copy
//! whose target the effect names ([CR 707.10c]), the target of the spell that made an ability
//! trigger, an X bounded as it is paid ([CR 107.3f]), piles an opponent separates
//! ([CR 700.3]) and a search whose cards an opponent chooses among.
//!
//! [CR 707.10c]: https://yawgatog.com/resources/magic-rules/#R70710c
//! [CR 107.3f]: https://yawgatog.com/resources/magic-rules/#R1073f
//! [CR 700.3]: https://yawgatog.com/resources/magic-rules/#R7003

use vellum_card::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use super::piles::takes_face_down;
use crate::{names, props};

const IVY: &str = names::IVY_GLEEFUL_SPELLTHIEF;
const SHANNA: &str = names::SHANNA_PURIFYING_BLADE;
const SPHINX: &str = names::SPHINX_OF_CLEAR_SKIES;
const THREATS: &str = names::THREATS_UNDETECTED;
const DUPLIMANCY: &str = names::VESUVAN_DUPLIMANCY;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const BLADE: &str = props::FLASH_CREATURE.card;
const GROWTH: &str = names::BATTLEGROWTH;
const BOLT: &str = names::LIGHTNING_BOLT;
const FRAY: &str = names::INTO_THE_FRAY;
const MIGHT: &str = names::KODAMAS_MIGHT;
const SPELL: &str = names::COUNTERSPELL;

const IVY_COPIES: &[Scenario] = &[
    Scenario::new("Ivy copies a spell aimed at another creature, and the copy targets Ivy")
        .interaction(&[GROWTH])
        .battlefield(P0, &[IVY, BEARS, names::FOREST])
        .hand(P0, &[GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(BEARS),
            stack(2),
            Resolve,
            ME.yes(),
            Resolve,
            ME.counters(IVY, CounterKind::PlusOne, 1),
            ME.counters(BEARS, CounterKind::PlusOne, 0),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("Ivy does not trigger on a spell that targets Ivy")
        .interaction(&[GROWTH])
        .battlefield(P0, &[IVY, names::FOREST])
        .hand(P0, &[GROWTH])
        .actions(&[ME.casts(GROWTH), stack(1), Resolve]),
    Scenario::new("Ivy still copies a spell that has been countered")
        .interaction(&[GROWTH])
        .battlefield(P0, &[IVY, BEARS, names::FOREST])
        .hand(P0, &[GROWTH])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[SPELL])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(BEARS),
            THEM.casts(SPELL),
            Resolve,
            Resolve,
            ME.yes(),
            Resolve,
            ME.counters(IVY, CounterKind::PlusOne, 1),
            ME.counters(BEARS, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Ivy copies a spell whose spliced card has a target, and retargets both")
        .interaction(&[FRAY, MIGHT])
        .battlefield(P0, &[IVY, BEARS, names::MOUNTAIN, names::FOREST])
        .hand(P0, &[FRAY, MIGHT])
        .actions(&[
            ME.casts(FRAY),
            ME.picks_up_to(MIGHT),
            ME.targets(BEARS),
            ME.targets(BEARS),
            stack(2),
            Resolve,
            ME.yes(),
            Resolve,
            ME.pt(IVY, 4, 3),
            ME.pt(BEARS, 2, 2),
            Resolve,
            ME.pt(BEARS, 4, 4),
        ]),
    Scenario::new("Ivy does not trigger when a spliced card targets a second creature")
        .interaction(&[FRAY, MIGHT])
        .battlefield(P0, &[IVY, BEARS, WOLF, names::MOUNTAIN, names::FOREST])
        .hand(P0, &[FRAY, MIGHT])
        .actions(&[
            ME.casts(FRAY),
            ME.picks_up_to(MIGHT),
            ME.targets(BEARS),
            ME.targets(WOLF),
            stack(1),
            Resolve,
        ]),
];

const DUPLIMANCY_COPIES: &[Scenario] = &[
    Scenario::new("Vesuvan Duplimancy copies the creature a spell targets")
        .interaction(&[GROWTH])
        .battlefield(P0, &[DUPLIMANCY, BEARS, names::FOREST])
        .hand(P0, &[GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            stack(2),
            Resolve,
            ME.controls(BEARS, 2),
            Resolve,
        ]),
    Scenario::new("Vesuvan Duplimancy copies a target that has left as it last existed")
        .interaction(&[GROWTH, BOLT])
        .battlefield(P0, &[DUPLIMANCY, BEARS, names::FOREST])
        .hand(P0, &[GROWTH])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(GROWTH),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            // Nobody has anything left to do, so the trigger resolves after the Bolt.
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(BEARS, 1),
        ]),
];

const SHANNA_PAYS: &[Scenario] = &[
    Scenario::new("Shanna pays X up to the life gained and draws that many")
        .battlefield(P0, &[SHANNA, names::ISLAND, names::ISLAND, names::ISLAND])
        .library(P0, &[BEARS, WOLF, names::ISLAND, names::FOREST])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SHANNA),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.yes(),
            ME.x(2),
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("Shanna asks nothing when no life was gained")
        .battlefield(P0, &[SHANNA, names::ISLAND])
        .library(P0, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

const SPHINX_PILES: &[Scenario] =
    &[
        Scenario::new("Sphinx of Clear Skies gives the pile its controller picks")
            .battlefield(P0, &[SPHINX, names::ISLAND, names::MOUNTAIN, names::FOREST])
            .library(P0, &[BEARS, WOLF, SPELL, names::SWAMP])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SPHINX),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                THEM.picks_up_to(BEARS),
                THEM.done_picking(),
                takes_face_down(ME),
                ME.has(Zone::Hand, BEARS, 1),
                ME.has_cards(Zone::Hand, 1),
                ME.has_cards(Zone::Graveyard, 2),
                ME.library_top(&[names::SWAMP]),
            ]),
    ];

const THREATS_SEARCH: &[Scenario] =
    &[
        Scenario::new("Threats Undetected finds different powers and keeps what is not chosen")
            .battlefield(P0, &[names::FOREST, names::FOREST, names::FOREST])
            .hand(P0, &[THREATS])
            .library(P0, &[BEARS, WOLF, THOPTER, BLADE])
            .actions(&[
                ME.casts(THREATS),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.picks_up_to(WOLF),
                ME.picks_up_to(THOPTER),
                THEM.picks(BEARS),
                THEM.picks(WOLF),
                ME.has(Zone::Hand, THOPTER, 1),
                ME.has_cards(Zone::Hand, 1),
                ME.has_cards(Zone::Library, 3),
            ]),
    ];

/// The scenarios of each card, by its name.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (IVY, IVY_COPIES),
    (DUPLIMANCY, DUPLIMANCY_COPIES),
    (SHANNA, SHANNA_PAYS),
    (SPHINX, SPHINX_PILES),
    (THREATS, THREATS_SEARCH),
];
