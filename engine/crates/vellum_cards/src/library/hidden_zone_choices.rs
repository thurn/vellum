//! Choices of where cards go as they leave a hidden zone: a card found in a library that goes to
//! the hand or the graveyard, a land that another player discarded, and cards of a look that go
//! to two places. The player who chooses does so as the instruction is followed
//! ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)), and an instruction finds a
//! card that the same effect put into a public zone
//! ([CR 400.7j](https://yawgatog.com/resources/magic-rules/#R4007j)): "If an effect causes an
//! object to move to a public zone, other parts of that effect can find that object."

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const GUIDANCE: &str = names::DINAS_GUIDANCE;
const LUMARETS: &str = names::FOLLOW_THE_LUMARETS;
const ROOTS: &str = names::MIND_ROOTS;
const EXPERIMENT: &str = names::ZIMONES_EXPERIMENT;
/// A sorcery for {W}: "You gain 5 life."
const HEALING: &str = names::CHAPLAINS_BLESSING;
const RIP: &str = names::REST_IN_PEACE;
/// "Creature cards in graveyards and libraries can't enter the battlefield."
const CAGE: &str = names::GRAFDIGGERS_CAGE;
const ARBOR: &str = names::DRYAD_ARBOR;
const BEARS: &str = props::GREEN_CREATURE.card;
const ARTIFACT: &str = props::ARTIFACT.card;
const FOREST: &str = names::FOREST;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;

/// The caster of a black-green spell for three mana, whose library holds one creature card.
const SEARCHING: Scenario = Scenario::setup()
    .battlefield(P0, &[SWAMP, FOREST, FOREST])
    .hand(P0, &[GUIDANCE])
    .library(P0, &[ISLAND, BEARS, PLAINS]);

const HAND_OR_GRAVEYARD: &[Scenario] = &[
    SEARCHING
        .titled("Dina's Guidance puts the creature card found into the hand")
        .actions(&[
            ME.casts(GUIDANCE),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.yes(),
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Graveyard, BEARS, 0),
            ME.has_cards(Zone::Library, 2),
        ]),
    SEARCHING
        .titled("Dina's Guidance puts the creature card found into the graveyard")
        .actions(&[
            ME.casts(GUIDANCE),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.no(),
            ME.has(Zone::Hand, BEARS, 0),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has_cards(Zone::Library, 2),
        ]),
    SEARCHING
        .titled("Dina's Guidance that finds nothing asks no place for it")
        .actions(&[
            ME.casts(GUIDANCE),
            Resolve,
            ME.done_picking(),
            ME.has_cards(Zone::Library, 3),
            ME.has_cards(Zone::Hand, 0),
            ME.has(Zone::Graveyard, GUIDANCE, 1),
        ]),
    SEARCHING
        .titled("Rest in Peace exiles the creature card Dina's Guidance sends to the graveyard")
        .interaction(&[RIP])
        .battlefield(P0, &[SWAMP, FOREST, FOREST, RIP])
        .actions(&[
            ME.casts(GUIDANCE),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.no(),
            ME.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Graveyard, BEARS, 0),
        ]),
];

/// The caster of Mind Roots, against an opponent whose two cards in hand are both discarded.
const DISCARDING: Scenario = Scenario::setup()
    .battlefield(P0, &[SWAMP, FOREST, FOREST])
    .hand(P0, &[ROOTS]);

const LAND_DISCARDED: &[Scenario] = &[
    DISCARDING
        .titled("Mind Roots puts a land the opponent discarded under its caster's control")
        .hand(P1, &[ISLAND, ARTIFACT])
        .actions(&[
            ME.casts(ROOTS),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(ISLAND),
            ME.yes(),
            ME.controls(ISLAND, 1),
            ME.tapped(ISLAND, 1),
            THEM.controls(ISLAND, 0),
            THEM.has(Zone::Graveyard, ARTIFACT, 1),
            THEM.has_cards(Zone::Graveyard, 1),
        ]),
    DISCARDING
        .titled("Mind Roots puts only one of two discarded lands onto the battlefield")
        .hand(P1, &[ISLAND, PLAINS])
        .actions(&[
            ME.casts(ROOTS),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(ISLAND),
            ME.yes(),
            ME.picks(PLAINS),
            ME.controls(PLAINS, 1),
            ME.controls(ISLAND, 0),
            THEM.has(Zone::Graveyard, ISLAND, 1),
        ]),
    DISCARDING
        .titled("Mind Roots may leave the discarded land in the graveyard")
        .hand(P1, &[ISLAND, ARTIFACT])
        .actions(&[
            ME.casts(ROOTS),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(ISLAND),
            ME.no(),
            ME.controls(ISLAND, 0),
            THEM.has(Zone::Graveyard, ISLAND, 1),
        ]),
    // A land that was in the graveyard before was not discarded this way.
    DISCARDING
        .titled("Mind Roots offers no land when none was discarded this way")
        .hand(P1, &[BEARS, ARTIFACT])
        .graveyard(P1, &[ISLAND])
        .actions(&[
            ME.casts(ROOTS),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(BEARS),
            ME.controls(ISLAND, 0),
            THEM.has_cards(Zone::Graveyard, 3),
            ME.has(Zone::Graveyard, ROOTS, 1),
        ]),
    DISCARDING
        .titled("Mind Roots finds a discarded land that Rest in Peace exiled")
        .interaction(&[RIP])
        .battlefield(P0, &[SWAMP, FOREST, FOREST, RIP])
        .hand(P1, &[ISLAND, ARTIFACT])
        .actions(&[
            ME.casts(ROOTS),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(ISLAND),
            ME.yes(),
            ME.controls(ISLAND, 1),
            ME.tapped(ISLAND, 1),
            THEM.has(Zone::Exile, ARTIFACT, 1),
        ]),
];

/// The caster of Zimone's Experiment, whose sixth card is never looked at.
const LOOKING: Scenario = Scenario::setup()
    .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
    .hand(P0, &[EXPERIMENT])
    .library(P0, &[ISLAND, BEARS, ARTIFACT, PLAINS, ARTIFACT, SWAMP]);

const LANDS_AND_OTHERS: &[Scenario] = &[
    LOOKING
        .titled("Zimone's Experiment puts a land onto the battlefield and a creature into hand")
        .actions(&[
            ME.casts(EXPERIMENT),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(ISLAND),
            ME.controls(ISLAND, 1),
            ME.tapped(ISLAND, 1),
            ME.has(Zone::Hand, BEARS, 1),
            ME.has_cards(Zone::Hand, 1),
            ME.library_top(&[SWAMP]),
            ME.has_cards(Zone::Library, 4),
        ]),
    LOOKING
        .titled("Zimone's Experiment may reveal nothing")
        .actions(&[
            ME.casts(EXPERIMENT),
            Resolve,
            ME.done_picking(),
            ME.has_cards(Zone::Hand, 0),
            ME.has_cards(Zone::Library, 6),
            ME.library_top(&[SWAMP]),
        ]),
    LOOKING
        .titled("Zimone's Experiment puts a land creature card onto the battlefield, not into hand")
        .interaction(&[ARBOR])
        .library(P0, &[ARBOR, BEARS, ARTIFACT, PLAINS, ARTIFACT, SWAMP])
        .actions(&[
            ME.casts(EXPERIMENT),
            Resolve,
            ME.picks_up_to(ARBOR),
            ME.picks_up_to(BEARS),
            ME.controls(ARBOR, 1),
            ME.tapped(ARBOR, 1),
            ME.has(Zone::Hand, ARBOR, 0),
            ME.has(Zone::Hand, BEARS, 1),
        ]),
    // It is a creature card revealed this way too, and is still in the library.
    LOOKING
        .titled("Zimone's Experiment puts a land creature card that can't enter into the hand")
        .interaction(&[ARBOR, CAGE])
        .battlefield(P1, &[CAGE])
        .library(P0, &[ARBOR, BEARS, ARTIFACT, PLAINS, ARTIFACT, SWAMP])
        .actions(&[
            ME.casts(EXPERIMENT),
            Resolve,
            ME.picks_up_to(ARBOR),
            ME.picks_up_to(PLAINS),
            ME.controls(PLAINS, 1),
            ME.controls(ARBOR, 0),
            ME.has(Zone::Hand, ARBOR, 1),
        ]),
];

/// The caster of Follow the Lumarets, whose fifth card is never looked at.
const FOLLOWING: Scenario = Scenario::setup()
    .battlefield(P0, &[FOREST, FOREST])
    .hand(P0, &[LUMARETS])
    .library(P0, &[ISLAND, BEARS, ARTIFACT, PLAINS, SWAMP]);

const ONE_OR_TWO: &[Scenario] = &[
    FOLLOWING
        .titled("Follow the Lumarets takes one card when its caster gained no life")
        .actions(&[
            ME.casts(LUMARETS),
            Resolve,
            ME.yes(),
            ME.picks(BEARS),
            ME.has(Zone::Hand, BEARS, 1),
            ME.has_cards(Zone::Hand, 1),
            ME.library_top(&[SWAMP]),
        ]),
    FOLLOWING
        .titled("Follow the Lumarets takes two cards after its caster gained life")
        .interaction(&[HEALING])
        .battlefield(P0, &[FOREST, FOREST, PLAINS])
        .hand(P0, &[LUMARETS, HEALING])
        .actions(&[
            ME.casts(HEALING),
            Resolve,
            ME.casts(LUMARETS),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(ISLAND),
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Hand, ISLAND, 1),
            ME.library_top(&[SWAMP]),
        ]),
    FOLLOWING
        .titled("Follow the Lumarets may take one card alone after its caster gained life")
        .interaction(&[HEALING])
        .battlefield(P0, &[FOREST, FOREST, PLAINS])
        .hand(P0, &[LUMARETS, HEALING])
        .actions(&[
            ME.casts(HEALING),
            Resolve,
            ME.casts(LUMARETS),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.done_picking(),
            ME.has(Zone::Hand, BEARS, 1),
            ME.has_cards(Zone::Hand, 1),
            ME.has_cards(Zone::Library, 4),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GUIDANCE, HAND_OR_GRAVEYARD),
    (ROOTS, LAND_DISCARDED),
    (EXPERIMENT, LANDS_AND_OTHERS),
    (LUMARETS, ONE_OR_TWO),
];
