//! Playing for ante ([CR 407](https://yawgatog.com/resources/magic-rules/#R407)).

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM};

use crate::{names, props};

const ATTORNEY: &str = names::DEMONIC_ATTORNEY;
const BEARS: &str = props::GREEN_CREATURE.card;
const SWAMPS: &[&str] = &[names::SWAMP, names::SWAMP, names::SWAMP];

/// A player who casts the card from three Swamps, with two cards in their library.
const CAST: Scenario = Scenario::setup()
    .battlefield(P0, SWAMPS)
    .hand(P0, &[ATTORNEY])
    .library(P0, &[names::PLAINS, names::ISLAND]);

/// To ante an object "is to put that object into the ante zone from whichever zone it’s
/// currently in" ([CR 407.4](https://yawgatog.com/resources/magic-rules/#R4074)). Each card there
/// is still its owner's.
const ANTES: &[Scenario] = &[
    CAST.titled("Each player antes the top card of their library")
        .library(P1, &[BEARS, names::FOREST])
        .actions(&[
            ME.casts(ATTORNEY),
            Resolve,
            ME.has(Zone::Ante, names::PLAINS, 1),
            ME.has_cards(Zone::Ante, 1),
            ME.has_cards(Zone::Library, 1),
            THEM.has(Zone::Ante, BEARS, 1),
            THEM.has_cards(Zone::Ante, 1),
            THEM.has_cards(Zone::Library, 1),
            ME.has(Zone::Graveyard, ATTORNEY, 1),
        ]),
    CAST.titled("A player with an empty library antes nothing")
        .library(P1, &[])
        .actions(&[
            ME.casts(ATTORNEY),
            Resolve,
            ME.has(Zone::Ante, names::PLAINS, 1),
            THEM.has_cards(Zone::Ante, 0),
        ]),
    CAST.titled("Cards join those already in the ante zone")
        .ante(P0, &[names::MOUNTAIN])
        .ante(P1, &[BEARS])
        .library(P1, &[names::FOREST, names::FOREST])
        .actions(&[
            ME.has(Zone::Ante, names::MOUNTAIN, 1),
            THEM.has(Zone::Ante, BEARS, 1),
            ME.casts(ATTORNEY),
            Resolve,
            ME.has(Zone::Ante, names::MOUNTAIN, 1),
            ME.has(Zone::Ante, names::PLAINS, 1),
            THEM.has(Zone::Ante, BEARS, 1),
            THEM.has(Zone::Ante, names::FOREST, 1),
        ]),
    Scenario::new("Each of three players antes a card")
        .seats(3)
        .battlefield(P0, SWAMPS)
        .hand(P0, &[ATTORNEY])
        .library(P0, &[names::PLAINS, names::ISLAND])
        .library(P1, &[BEARS, names::FOREST])
        .library(P2, &[names::MOUNTAIN, names::FOREST])
        .actions(&[
            ME.casts(ATTORNEY),
            Resolve,
            ME.has(Zone::Ante, names::PLAINS, 1),
            THEM.has(Zone::Ante, BEARS, 1),
            Player(P2).has(Zone::Ante, names::MOUNTAIN, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(ATTORNEY, ANTES)];
