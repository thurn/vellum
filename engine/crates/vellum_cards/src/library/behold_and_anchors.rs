//! Beholding, one object of a quality in hand or on the battlefield as a cost (see [CR 701.4a]),
//! and the abilities after the anchor word a permanent chose as it entered (see [CR 614.12c]).
//!
//! [CR 614.12c]: https://yawgatog.com/resources/magic-rules/#R61412c
//! [CR 701.4a]: https://yawgatog.com/resources/magic-rules/#R7014a

use vellum_engine::DecisionKind;
use vellum_engine::TurnStep;
use vellum_engine::Zone;
use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, advance_to};

use crate::names;

const EXHALE: &str = names::OSSEOUS_EXHALE;
const SIEGE: &str = names::HOLLOWMURK_SIEGE;
const MIRROR: &str = names::MIRAGE_MIRROR;
const HATCHLING: &str = names::DRAGON_HATCHLING;
const SHIVAN: &str = names::SHIVAN_DRAGON;
const OTHER: &str = names::PEARLED_UNICORN;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const REGIMEN: &str = names::SPARRING_REGIMEN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Player 0 casts Osseous Exhale and beholds a Dragon.
const BEHOLDS: Action = Action::Cast {
    player: P0,
    card: EXHALE,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// Player 1's Grizzly Bears attack player 0. Player 1 could answer a spell with the Lightning Bolt
/// they hold, so a spell player 0 casts then waits on the stack.
const ATTACKED: Scenario = Scenario::setup()
    .at(1, P1, TurnStep::BeginningOfCombat)
    .battlefield(P1, &[BEARS, MOUNTAIN])
    .hand(P1, &[BOLT]);

const BEHOLD: &[Scenario] = &[
    ATTACKED
        .titled("Osseous Exhale beholds a Dragon in hand, which stays there")
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[EXHALE, HATCHLING])
        .actions(&[
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.passes(),
            BEHOLDS,
            ME.has(Zone::Hand, HATCHLING, 1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Hand, HATCHLING, 1),
            ME.life(22),
        ]),
    ATTACKED
        .titled("A Dragon that dies after it was beheld still counts for Osseous Exhale")
        .battlefield(P0, &[PLAINS, PLAINS, HATCHLING])
        .hand(P0, &[EXHALE])
        .actions(&[
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.passes(),
            BEHOLDS,
            ME.controls(HATCHLING, 1),
            THEM.casts(BOLT),
            THEM.targets(HATCHLING),
            Resolve,
            ME.has(Zone::Graveyard, HATCHLING, 1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.life(22),
        ]),
    ATTACKED
        .titled("Osseous Exhale gains no life when no Dragon was beheld")
        .battlefield(P0, &[PLAINS, PLAINS, HATCHLING])
        .hand(P0, &[EXHALE])
        .actions(&[
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.passes(),
            ME.casts(EXHALE),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.life(20),
        ]),
    ATTACKED
        .titled("Osseous Exhale asks which Dragon to behold, in hand or on the battlefield")
        .battlefield(P1, &[BEARS, OTHER, MOUNTAIN])
        .battlefield(P0, &[PLAINS, PLAINS, HATCHLING])
        .hand(P0, &[EXHALE, SHIVAN])
        .actions(&[
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.attacks_with(OTHER),
            THEM.passes(),
            BEHOLDS,
            ME.targets(BEARS),
            ME.deciding(DecisionKind::ChooseObject, 2),
        ]),
];

/// The other enchantment puts a +1/+1 counter on the attacker as well, so each word's ability has
/// its chance to trigger.
const SIEGE_ENTERS: Scenario = Scenario::setup()
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[SWAMP, FOREST, BEARS, REGIMEN])
    .hand(P0, &[SIEGE])
    .library(P0, &[ISLAND; 3]);

const ANCHORS: &[Scenario] = &[
    SIEGE_ENTERS
        .titled("Hollowmurk Siege asks for one of its two words as it enters")
        .actions(&[ME.casts(SIEGE), Resolve, ME.deciding(DecisionKind::Mode, 2)]),
    SIEGE_ENTERS
        .titled("Hollowmurk Siege with Sultai chosen draws a card and gives no counter")
        .actions(&[
            ME.casts(SIEGE),
            Resolve,
            ME.chooses_anchor("Sultai"),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            Resolve,
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 1),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("Hollowmurk Siege with Abzan chosen gives a counter and draws nothing")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[SWAMP, FOREST, BEARS])
        .hand(P0, &[SIEGE])
        .library(P0, &[ISLAND; 3])
        .actions(&[
            ME.casts(SIEGE),
            Resolve,
            ME.chooses_anchor("Abzan"),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Hand, ISLAND, 0),
            THEM.life(17),
        ]),
];

const BECOMES_A_COPY: &[Scenario] = &[Scenario::new(
    "A permanent that becomes a copy of Hollowmurk Siege has neither of its abilities",
)
.interaction(&[SIEGE])
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(P0, &[SWAMP, FOREST, ISLAND, ISLAND, BEARS, MIRROR])
.hand(P0, &[SIEGE])
.library(P0, &[ISLAND; 3])
.actions(&[
    ME.casts(SIEGE),
    Resolve,
    ME.chooses_anchor("Abzan"),
    ME.activates(MIRROR, 0),
    ME.targets(SIEGE),
    Resolve,
    ME.controls(SIEGE, 2),
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(BEARS),
    Resolve,
    ME.counters(BEARS, CounterKind::PlusOne, 1),
    advance_to(1, TurnStep::PostcombatMain),
    ME.has(Zone::Hand, ISLAND, 0),
    THEM.life(17),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(EXHALE, BEHOLD), (SIEGE, ANCHORS), (MIRROR, BECOMES_A_COPY)];
