//! Assimilate ([CR 701.72](https://yawgatog.com/resources/magic-rules/#R70172)).

use vellum_card::{CounterKind, Subtype};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const CUBE: &str = names::BORG_CUBE;
const DEATH: &str = names::DEATH_IS_IRRELEVANT;
const BEARS: &str = names::GRIZZLY_BEARS;
const ARBOR: &str = names::DRYAD_ARBOR;

/// A card in an opponent's graveyard enters under the assimilating player's control
/// ([CR 701.72b](https://yawgatog.com/resources/magic-rules/#R70172b)): "put it onto the battlefield
/// under your control with a +1/+1 counter on it. It's a Borg artifact creature." Dryad Arbor
/// loses only its creature type: "it will be an Artifact Land Creature – Forest Borg."
static DEATH_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("An assimilated Dryad Arbor is a Forest Borg with a +1/+1 counter")
            .interaction(&[ARBOR])
            .battlefield(P0, &[DEATH])
            .graveyard(P1, &[ARBOR])
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(ARBOR, 1),
                ME.creature(ARBOR, true),
                ME.counters(ARBOR, CounterKind::PlusOne, 1),
                ME.pt(ARBOR, 2, 2),
                ME.has_subtype(ARBOR, Subtype::Borg, true),
                ME.has_subtype(ARBOR, Subtype::Forest, true),
                ME.has_subtype(ARBOR, Subtype::Dryad, false),
                THEM.has(Zone::Graveyard, ARBOR, 0),
            ]),
    ];

/// Borg Cube exiles a creature the first time it attacks, since it can't assimilate then, and
/// assimilates that card the second time.
static CUBE_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Borg Cube exiles a creature with one attack and assimilates it with the next",
)
.permanents(
    P0,
    &[Permanent::new(CUBE).counters(CounterKind::Charge, 12)],
)
.library(P0, &[names::ISLAND; 3])
.battlefield(P1, &[BEARS])
.library(P1, &[names::ISLAND; 3])
.actions(&[
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(CUBE),
    ME.target_count(1),
    ME.targets(BEARS),
    Resolve,
    THEM.has(Zone::Exile, BEARS, 1),
    advance_to(3, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(CUBE),
    ME.target_count(0),
    Resolve,
    THEM.has(Zone::Exile, BEARS, 0),
    ME.controls(BEARS, 1),
    ME.counters(BEARS, CounterKind::PlusOne, 1),
    ME.pt(BEARS, 3, 3),
    ME.has_subtype(BEARS, Subtype::Borg, true),
    ME.has_subtype(BEARS, Subtype::Bear, false),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(CUBE, CUBE_SCENARIOS), (DEATH, DEATH_SCENARIOS)];
