//! Storm that an emblem gives the spells of its player
//! ([CR 702.40](https://yawgatog.com/resources/magic-rules/#R70240)).

use vellum_engine::Zone;
use vellum_engine::state::CounterKind;
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::names;

const RAL: &str = names::RAL_CRACKLING_WIT;
const STRIKE: &str = names::LIGHTNING_STRIKE;
const COUNTER: &str = names::COUNTERSPELL;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Storm ([CR 702.40a](https://yawgatog.com/resources/magic-rules/#R70240a)): "copy it for
/// each other spell that was cast before it this turn." The opponent's instant is the first
/// spell of the turn and gets no copy. The emblem's player then casts the second, copied
/// once, and the third, copied twice: a copy is not cast, so it is not counted.
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("An emblem's storm counts every player's spells and no copies")
        .interaction(&[STRIKE])
        .permanents(
            P0,
            &[
                Permanent::new(RAL).counters(CounterKind::Loyalty, 10),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[STRIKE, STRIKE])
        .library(P0, &[names::ISLAND; 5])
        .permanents(P1, &[Permanent::new(MOUNTAIN), Permanent::new(MOUNTAIN)])
        .hand(P1, &[STRIKE])
        .library(P1, &[names::ISLAND; 2])
        .actions(&[
            Action::activate(P0, RAL, 3),
            Resolve,
            ME.has(Zone::Graveyard, RAL, 1),
            ME.passes(),
            THEM.casts(STRIKE),
            THEM.targets_player(ME),
            Resolve,
            ME.life(17),
            ME.casts(STRIKE),
            ME.targets_player(THEM),
            Resolve,
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            Resolve,
            THEM.life(14),
            ME.casts(STRIKE),
            ME.targets_player(THEM),
            Resolve,
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            THEM.life(5),
        ]),
    // The second spell of the turn is countered under the emblem's trigger, which uses the
    // spell's last known information (see CR 608.2h).
    Scenario::new("A countered spell is still copied by granted storm")
        .interaction(&[STRIKE])
        .permanents(
            P0,
            &[
                Permanent::new(RAL).counters(CounterKind::Loyalty, 10),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[STRIKE, STRIKE])
        .library(P0, &[names::ISLAND; 5])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            Action::activate(P0, RAL, 3),
            Resolve,
            ME.casts(STRIKE),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(17),
            ME.casts(STRIKE),
            ME.targets_player(THEM),
            THEM.casts(COUNTER),
            Resolve,
            ME.has(Zone::Graveyard, STRIKE, 2),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.life(14),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(RAL, SCENARIOS)];
