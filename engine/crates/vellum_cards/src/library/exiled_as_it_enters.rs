//! Cards a permanent exiles as it enters, and its ability that refers to them
//! ([CR 607.2b](https://yawgatog.com/resources/magic-rules/#R6072b)).

use vellum_engine::Zone;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve};

use crate::{names, props};

const OOZE: &str = names::MIMEOPLASM_REVERED_ONE;
const BEARS: &str = props::GREEN_CREATURE.card;
const SPIRIT: &str = props::FLIER.card;
const SIX_LANDS: &[&str] = &[
    names::SWAMP,
    names::FOREST,
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
];

const ENTERS: &[Scenario] = &[
    Scenario::new("A permanent becomes a copy of a card it exiled as it entered")
        .battlefield(P0, SIX_LANDS)
        .hand(P0, &[OOZE])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.casts(OOZE),
            ME.x(1),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.has(Zone::Exile, BEARS, 1),
            ME.pt(OOZE, 3, 3),
            ME.activates(OOZE, 1),
            Resolve,
            // A 0/0 with its three counters, and the ability it copies itself with.
            ME.controls(OOZE, 0),
            ME.pt(BEARS, 3, 3),
        ]),
    Scenario::new("X is the most cards a permanent exiles as it enters")
        .battlefield(P0, SIX_LANDS)
        .hand(P0, &[OOZE])
        .graveyard(P0, &[BEARS, SPIRIT, BEARS])
        .actions(&[
            ME.casts(OOZE),
            ME.x(2),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(SPIRIT),
            ME.pt(OOZE, 6, 6),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("A permanent may exile fewer cards than X as it enters")
        .battlefield(P0, SIX_LANDS)
        .hand(P0, &[OOZE])
        .graveyard(P0, &[BEARS, SPIRIT])
        .actions(&[
            ME.casts(OOZE),
            ME.x(2),
            Resolve,
            ME.picks_up_to(SPIRIT),
            ME.done_picking(),
            ME.pt(OOZE, 3, 3),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(OOZE, ENTERS)];
