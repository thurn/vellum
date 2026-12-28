//! A spell or ability put onto the stack whose target is reselected at random (Grip of Chaos),
//! and a token whose color and creature type its maker chose as it entered (Riptide Replicator).

use vellum_card::Colors;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const GRIP: &str = names::GRIP_OF_CHAOS;
const PINGER: &str = names::PRODIGAL_SORCERER;
const REPLICATOR: &str = names::RIPTIDE_REPLICATOR;
const ATOG: &str = names::ATOG;

/// An activated ability with a target is put onto the stack too, and one without is not asked
/// about: only the first has Grip of Chaos's ability above it.
const ABILITIES: &[Scenario] = &[
    Scenario::new("Grip of Chaos triggers on an activated ability with one target")
        .interaction(&[PINGER])
        .battlefield(P0, &[GRIP])
        .battlefield(P1, &[PINGER])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.activates(PINGER, 0),
            THEM.targets_player(ME),
            stack(2),
            Resolve,
            stack(1),
        ]),
    Scenario::new("Grip of Chaos doesn't trigger on an ability with no target")
        .interaction(&[ATOG])
        .battlefield(P0, &[GRIP, ATOG, props::COLORLESS_CREATURE.card])
        .actions(&[ME.activates(ATOG, 0), stack(1), Resolve, ME.pt(ATOG, 3, 4)]),
];

/// The ability reads what its source chose and counted as it last was on the battlefield
/// ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "if it's no longer in that
/// zone ... the effect uses the object's last known information."
const DEPARTED: &[Scenario] = &[Scenario::new(
    "A Riptide Replicator sacrificed in response still says the token's color, type and size",
)
.interaction(&[ATOG, "Elk Token"])
.battlefield(
    P0,
    &[
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        ATOG,
    ],
)
.battlefield(P1, &[props::VANILLA.card])
.hand(P0, &[REPLICATOR])
.actions(&[
    ME.casts(REPLICATOR),
    ME.x(3),
    Resolve,
    ME.chooses_color(Colors::GREEN),
    ME.chooses_named("Elk"),
    ME.activates(REPLICATOR, 2),
    ME.activates(ATOG, 0),
    Resolve,
    Resolve,
    ME.has(Zone::Graveyard, REPLICATOR, 1),
    ME.token_pt("Elk Token", 3, 3),
    ME.colored(Zone::Battlefield, "Elk Token", Colors::GREEN),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(GRIP, ABILITIES), (REPLICATOR, DEPARTED)];
