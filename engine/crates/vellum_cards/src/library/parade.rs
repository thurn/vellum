//! A bonus for each creature by its place in an order its controller chooses
//! ([`vellum_card::ChoiceEffect::ModifyInChosenOrder`]).

use vellum_engine::TurnStep;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const SPECTACULAR: &str = names::STARLIGHT_SPECTACULAR;
const THREATEN: &str = names::THREATEN;
const MURDER: &str = names::MURDER;
/// A 1/1 with hexproof.
const SCOUT: &str = names::GLADECOVER_SCOUT;
/// A 3/3.
const GIANT: &str = names::HILL_GIANT;
/// A 2/2.
const BEARS: &str = names::GRIZZLY_BEARS;
/// A 2/1.
const SAMBAR: &str = props::VANILLA.card;

const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;

const SCENARIOS: &[Scenario] = &[
    Scenario::new("creatures get +0, +1 and +2 by the order chosen, a hexproof one too")
        .battlefield(P0, &[SPECTACULAR, BEARS, GIANT, SCOUT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.picks(SCOUT),
            ME.picks(GIANT),
            ME.pt(SCOUT, 1, 1),
            ME.pt(GIANT, 4, 4),
            ME.pt(BEARS, 4, 4),
        ]),
    Scenario::new("two Spectaculars each have their own order")
        .battlefield(P0, &[SPECTACULAR, SPECTACULAR, BEARS, GIANT, SCOUT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.picks(SCOUT),
            ME.picks(GIANT),
            Resolve,
            ME.picks(BEARS),
            ME.picks(GIANT),
            ME.pt(SCOUT, 3, 3),
            ME.pt(GIANT, 5, 5),
            ME.pt(BEARS, 4, 4),
        ]),
    Scenario::new("a stolen creature takes its place in the order")
        .battlefield(P0, &[SPECTACULAR, BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(vellum_scenario::P1, &[SAMBAR])
        .hand(P0, &[THREATEN])
        .actions(&[
            ME.casts(THREATEN),
            ME.targets(SAMBAR),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.picks(BEARS),
            ME.pt(BEARS, 2, 2),
            ME.pt(SAMBAR, 3, 2),
        ])
        .interaction(&[THREATEN]),
    Scenario::new("a creature gone before the ability resolves gets no place")
        .battlefield(P0, &[SPECTACULAR, BEARS, GIANT, SCOUT])
        .battlefield(vellum_scenario::P1, &[SWAMP, SWAMP, SWAMP])
        .hand(vellum_scenario::P1, &[MURDER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.casts(MURDER),
            THEM.targets(BEARS),
            Resolve,
            Resolve,
            ME.picks(SCOUT),
            ME.pt(SCOUT, 1, 1),
            ME.pt(GIANT, 4, 4),
        ])
        .interaction(&[MURDER]),
    Scenario::new("with no creatures nothing is asked")
        .battlefield(P0, &[SPECTACULAR])
        .actions(&[advance_to(1, TurnStep::BeginningOfCombat), Resolve]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(SPECTACULAR, SCENARIOS)];
