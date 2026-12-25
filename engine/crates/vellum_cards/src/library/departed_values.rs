//! What an ability reads of the object it triggered on once that object has left
//! ([CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's last known
//! information."
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const RAKDOS: &str = names::RAKDOS_THE_MUSCLE;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;

/// The mana value of a sacrificed creature. The cards exiled may be played with mana of any type
/// until the player's next end step, which is this turn's.
pub const SACRIFICED_MANA_VALUE: &[Scenario] = &[
    Scenario::new("Rakdos exiles two cards for a sacrificed creature of mana value 2")
        .interaction(&[BOLT])
        .battlefield(P0, &[RAKDOS, BEARS, ISLAND])
        .library(P1, &[BOLT, MOUNTAIN, ISLAND, ISLAND])
        .actions(&[
            ME.activates(RAKDOS, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            THEM.has_cards(Zone::Exile, 2),
            Resolve,
            ME.tapped(RAKDOS, 1),
            ME.plays(MOUNTAIN),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.controls(MOUNTAIN, 1),
            THEM.has(Zone::Graveyard, BOLT, 1),
        ]),
    Scenario::new("Rakdos exiles nothing for a sacrificed creature of mana value 0")
        .battlefield(P0, &[RAKDOS, names::ORNITHOPTER])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(RAKDOS, 1),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.has_cards(Zone::Exile, 0),
            THEM.has_cards(Zone::Library, 3),
        ]),
];

const DUPLICATOR: &str = names::ESOTERIC_DUPLICATOR;
const RAVAGER: &str = names::ARCBOUND_RAVAGER;
const MASK: &str = names::MASK_OF_THE_JADECRAFTER;
const GOLEM: &str = "Golem Token";

/// A delayed ability copies a token that no longer exists. The size of an X/X token is one of
/// its copiable values ([CR 707.2](https://yawgatog.com/resources/magic-rules/#R7072)), so the
/// copy keeps it.
pub const SACRIFICED_SIZED_TOKEN: &[Scenario] =
    &[
        Scenario::new("Esoteric Duplicator copies a sacrificed 3/3 Golem token at its size")
            .interaction(&[RAVAGER, MASK])
            .battlefield(
                P0,
                &[DUPLICATOR, MASK, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
            )
            .permanents(
                P0,
                &[Permanent::new(RAVAGER)
                    .counters(CounterKind::PlusOne, 1)
                    .tapped()],
            )
            .actions(&[
                ME.activates(MASK, 0),
                ME.x(3),
                Resolve,
                ME.no(),
                Resolve,
                ME.token_pt(GOLEM, 3, 3),
                ME.activates(RAVAGER, 0),
                ME.picks(GOLEM),
                Resolve,
                ME.yes(),
                ME.controls(GOLEM, 0),
                Resolve,
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                ME.controls(GOLEM, 1),
                ME.token_pt(GOLEM, 3, 3),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (RAKDOS, SACRIFICED_MANA_VALUE),
    (DUPLICATOR, SACRIFICED_SIZED_TOKEN),
];
