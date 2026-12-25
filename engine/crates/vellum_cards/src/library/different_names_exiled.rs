//! Scenarios for a search for cards with different names ([CR 201.2b]) that the searching
//! permanent exiles, which its other ability then names ([CR 607.2a]).
//!
//! [CR 201.2b]: https://yawgatog.com/resources/magic-rules/#R2012b
//! [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a

use vellum_card::Zone;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve, advance_to};

use crate::names;

const JOURNEY: &str = names::OMENPATH_JOURNEY;
const FLICKER: &str = names::FLICKER_OF_FATE;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

const DIFFERENT_NAMES: &[Scenario] = &[
    Scenario::new("Omenpath Journey takes one of two lands that share a name and puts it back")
        .battlefield(P0, &[FOREST, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[JOURNEY])
        .library(P0, &[SWAMP, SWAMP])
        .actions(&[
            ME.casts(JOURNEY),
            Resolve,
            Resolve,
            ME.picks_up_to(SWAMP),
            ME.has(Zone::Exile, SWAMP, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Exile, SWAMP, 0),
            ME.controls(SWAMP, 1),
        ]),
    Scenario::new("Omenpath Journey that found nothing puts nothing onto the battlefield")
        .battlefield(P0, &[FOREST, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[JOURNEY])
        .library(P0, &[SWAMP])
        .actions(&[
            ME.casts(JOURNEY),
            Resolve,
            Resolve,
            ME.done_picking(),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Exile, SWAMP, 0),
            ME.controls(SWAMP, 0),
        ]),
    // CR 400.7: "An object that moves from one zone to another becomes a new object with no
    // memory of, or relation to, its previous existence."
    Scenario::new("Omenpath Journey that left and came back knows none of the cards")
        .interaction(&[FLICKER])
        .battlefield(P0, &[FOREST, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[JOURNEY, FLICKER])
        .library(P0, &[SWAMP, ISLAND])
        .actions(&[
            ME.casts(JOURNEY),
            Resolve,
            Resolve,
            ME.picks_up_to(SWAMP),
            ME.done_picking(),
            ME.casts(FLICKER),
            Resolve,
            Resolve,
            ME.done_picking(),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Exile, SWAMP, 1),
            ME.controls(SWAMP, 0),
        ]),
    Scenario::new("two Omenpath Journeys each put back their own card")
        .battlefield(
            P0,
            &[
                FOREST, FOREST, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .hand(P0, &[JOURNEY, JOURNEY])
        .library(P0, &[SWAMP, ISLAND])
        .actions(&[
            ME.casts(JOURNEY),
            Resolve,
            Resolve,
            ME.picks_up_to(SWAMP),
            ME.done_picking(),
            ME.casts(JOURNEY),
            Resolve,
            Resolve,
            ME.picks_up_to(ISLAND),
            advance_to(1, TurnStep::PostcombatMain),
            ME.passes(),
            ME.chooses(DecisionKind::TriggerOrder, JOURNEY),
            Resolve,
            Resolve,
            ME.controls(SWAMP, 1),
            ME.controls(ISLAND, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(JOURNEY, DIFFERENT_NAMES)];
