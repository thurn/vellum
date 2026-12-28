//! Space sculptor: who assigns which creature to a sector, and what the sectors do.

use vellum_card::{CounterKind, DecisionKind};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const BELEREN: &str = names::SPACE_BELEREN;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const ANGEL: &str = names::SERRA_ANGEL;

const ALPHA: u8 = 0;
const BETA: u8 = 1;
const GAMMA: u8 = 2;

const SECTORS: &[Scenario] = &[
    Scenario::new("A creature can be blocked this turn only by a creature in its sector")
        .battlefield(P0, &[BELEREN, BEARS])
        .battlefield(P1, &[GIANT, ANGEL])
        .actions(&[
            THEM.chooses_number(ALPHA),
            THEM.chooses_number(BETA),
            ME.chooses_number(BETA),
            ME.activates(BELEREN, 0),
            ME.has_loyalty(BELEREN, 4),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.chooses(DecisionKind::Blocker, ANGEL),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.life(20),
        ]),
    Scenario::new("Each creature in the chosen sector gets a counter, whoever controls it")
        .battlefield(P0, &[BELEREN, BEARS])
        .battlefield(P1, &[GIANT, ANGEL])
        .actions(&[
            THEM.chooses_number(GAMMA),
            THEM.chooses_number(BETA),
            ME.chooses_number(GAMMA),
            ME.activates(BELEREN, 1),
            Resolve,
            ME.chooses_number(GAMMA),
            ME.pt(BEARS, 3, 3),
            THEM.pt(GIANT, 4, 4),
            THEM.pt(ANGEL, 4, 4),
        ]),
    Scenario::new("The sectors last until the ability of a planeswalker with no loyalty resolves")
        .permanents(
            P0,
            &[
                Permanent::new(BELEREN).counters(CounterKind::Loyalty, 5),
                Permanent::new(BEARS),
            ],
        )
        .battlefield(P1, &[GIANT, ANGEL])
        .actions(&[
            THEM.chooses_number(ALPHA),
            THEM.chooses_number(BETA),
            ME.chooses_number(BETA),
            ME.activates(BELEREN, 2),
            ME.has(Zone::Graveyard, BELEREN, 1),
            Resolve,
            ME.chooses_number(ALPHA),
            THEM.has(Zone::Graveyard, GIANT, 1),
            THEM.controls(ANGEL, 1),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("A creature that enters later is assigned to a sector too")
        .battlefield(P0, &[BELEREN, names::FOREST, names::FOREST])
        .hand(P0, &[BEARS])
        .battlefield(P1, &[GIANT])
        .actions(&[
            THEM.chooses_number(BETA),
            ME.casts(BEARS),
            Resolve,
            ME.chooses_number(ALPHA),
            ME.activates(BELEREN, 1),
            Resolve,
            ME.chooses_number(ALPHA),
            ME.pt(BEARS, 3, 3),
            THEM.pt(GIANT, 3, 3),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(BELEREN, SECTORS)];
