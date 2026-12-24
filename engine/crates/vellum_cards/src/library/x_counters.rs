//! "Pay X {E}": an X paid with the player's own counters, and the targets "with mana value X"
//! it must leave something to choose.

use vellum_engine::{DecisionKind, Zone, state::CounterKind};
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{Counters, ME, Resolve};

use crate::{names, props};

const NIGHTMARE: &str = names::CHTHONIAN_NIGHTMARE;
const RYDIA: &str = names::RYDIA_SUMMONER_OF_MIST;
/// A Saga of mana value 5.
const SAGA: &str = names::THE_ELDEST_REBORN;
const ONE_DROP: &str = names::SAVANNAH_LIONS;
const THREE_DROP: &str = names::HIRED_BLADE;
/// In a hand, it is something else to do, so that the player is asked at all.
const ZERO_DROP: &str = names::ORNITHOPTER;
const FODDER: &str = props::VANILLA.card;

const FIVE_ENERGY: &[Counters] = &[Counters {
    kind: CounterKind::Energy,
    count: 5,
}];
const TWO_ENERGY: &[Counters] = &[Counters {
    kind: CounterKind::Energy,
    count: 2,
}];

/// X is announced before the target (see CR 601.2b and CR 602.2b), so only an X that some card
/// in the graveyard has and the player's energy covers is offered.
pub const PAY_X_ENERGY: &[Scenario] = &[
    Scenario::new("X is the mana value of a creature card to return, paid with energy")
        .battlefield(P0, &[NIGHTMARE, FODDER])
        .graveyard(P0, &[ONE_DROP, THREE_DROP])
        .player_counters(P0, FIVE_ENERGY)
        .actions(&[
            ME.activates(NIGHTMARE, 1),
            // 1 and 3 are offered, and nothing between or above them.
            ME.deciding(DecisionKind::X, 2),
            ME.x(3),
            ME.player_counters(CounterKind::Energy, 2),
            ME.has(Zone::Graveyard, FODDER, 1),
            ME.has(Zone::Hand, NIGHTMARE, 1),
            Resolve,
            ME.controls(THREE_DROP, 1),
            ME.has(Zone::Graveyard, ONE_DROP, 1),
        ]),
    Scenario::new("With too little energy for any creature card, the ability is not offered")
        .battlefield(P0, &[NIGHTMARE, FODDER])
        .hand(P0, &[ZERO_DROP])
        .graveyard(P0, &[THREE_DROP])
        .player_counters(P0, TWO_ENERGY)
        .actions(&[ME.can_activate(NIGHTMARE, false)]),
    Scenario::new("X = 0 returns a creature card with mana value 0 with no energy")
        .battlefield(P0, &[NIGHTMARE, FODDER])
        .graveyard(P0, &[ZERO_DROP, THREE_DROP])
        .actions(&[
            // 0 is the only X, so it is not asked for.
            ME.activates(NIGHTMARE, 1),
            Resolve,
            ME.controls(ZERO_DROP, 1),
            ME.has(Zone::Graveyard, THREE_DROP, 1),
            ME.has(Zone::Graveyard, FODDER, 1),
            ME.has(Zone::Hand, NIGHTMARE, 1),
            ME.player_counters(CounterKind::Energy, 0),
        ]),
];

/// An X paid with mana leaves the same gaps: the ability is offered for the one X that a card in the
/// graveyard has, though no card has mana value 0.
pub const PAY_X_MANA: &[Scenario] =
    &[
        Scenario::new("Rydia returns a Saga when only a larger X has a target")
            .interaction(&[SAGA])
            .battlefield(
                P0,
                &[
                    RYDIA,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                ],
            )
            .graveyard(P0, &[SAGA])
            .actions(&[
                ME.activates(RYDIA, 1),
                Resolve,
                ME.controls(SAGA, 1),
                ME.tapped(names::FOREST, 5),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(NIGHTMARE, PAY_X_ENERGY), (RYDIA, PAY_X_MANA)];
