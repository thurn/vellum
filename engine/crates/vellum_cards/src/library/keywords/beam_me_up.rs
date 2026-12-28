//! Scenarios for the beam me up that another card gives cards in a graveyard, and for creatures
//! that can't be beamed up.
//!
//! [CR 702.196b](https://yawgatog.com/resources/magic-rules/#R702196b): "If a creature can't be
//! beamed up, its controller can't return it to its owner's hand to pay the portion of a beam me up
//! cost that requires them to return a creature they control to its owner's hand."

use vellum_engine::Zone;
use vellum_engine::card::{Castings, FaceIx};
use vellum_scenario::{Action, P0, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

const SCOTTY: &str = names::SCOTTY_MIRACLE_WORKER;
const MAROONED: &str = names::MAROONED;
const SIGNAL: &str = names::OPEN_COMMUNICATIONS;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;

const fn beams(card: &'static str, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs,
    }
}

/// The cast for the beam me up that Scotty gives.
const GRANTED: Castings = Castings::NONE.with_keyed(3);

/// "During your main phase, each card in your graveyard has beam me up. The beam me up cost is equal
/// to that spell's mana cost. Scotty can't be beamed up to cast a spell this way."
pub const SCENARIOS: &[Scenario] = &[
    // The Bears are the one creature that can pay, so they are returned without a choice.
    Scenario::new("a card is cast for the beam me up Scotty gives it, and Scotty stays")
        .interaction(&[BOLT])
        .battlefield(P0, &[SCOTTY, BEARS, MOUNTAIN])
        .graveyard(P0, &[BOLT])
        .actions(&[
            beams(BOLT, GRANTED),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.has(Zone::Exile, BOLT, 1),
            ME.has(Zone::Hand, BEARS, 1),
            ME.controls(SCOTTY, 1),
        ]),
    // Its own cost is {2}{U}.
    Scenario::new("Scotty is returned for the beam me up that a card prints")
        .interaction(&[SIGNAL])
        .battlefield(P0, &[SCOTTY, ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[SIGNAL])
        .actions(&[
            beams(SIGNAL, Castings::only(0)),
            ME.controls(SCOTTY, 0),
            ME.has(Zone::Hand, SCOTTY, 1),
            Resolve,
            ME.has(Zone::Exile, SIGNAL, 1),
        ]),
];

/// "Enchanted permanent ... can't be beamed up."
pub const STRANDED: &[Scenario] =
    &[
        Scenario::new("a marooned creature isn't returned to beam up a spell")
            .interaction(&[SIGNAL])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, BEARS, GIANT])
            .hand(P0, &[MAROONED])
            .graveyard(P0, &[SIGNAL])
            .actions(&[
                ME.casts(MAROONED),
                ME.targets(BEARS),
                Resolve,
                Resolve,
                ME.no(),
                beams(SIGNAL, Castings::only(0)),
                ME.has(Zone::Hand, GIANT, 1),
                ME.controls(BEARS, 1),
                Resolve,
                ME.has(Zone::Exile, SIGNAL, 1),
            ]),
    ];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[(SCOTTY, SCENARIOS), (MAROONED, STRANDED)];
