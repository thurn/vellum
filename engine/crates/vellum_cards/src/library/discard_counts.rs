//! How many cards a player discards and how many they draw afterward.
//!
//! "That many", of each player's own cards ([`vellum_card::Amount::DiscardedThisWayBy`]): what
//! a player discarded in the resolution, counted for that player alone and for that resolution
//! alone ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)).

use vellum_card::Zone;
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM};

use crate::names;

const DEAL: &str = names::DARK_DEAL;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;

const SCENARIOS: &[Scenario] = &[
    Scenario::new("Each of three players draws one fewer than that player discarded")
        .seats(3)
        .battlefield(P0, &[SWAMP; 3])
        .hand(P0, &[DEAL, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P2, &[PLAINS, PLAINS])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .library(P2, &[ISLAND; 4])
        .actions(&[
            ME.casts(DEAL),
            Resolve,
            ME.has_cards(Zone::Hand, 3),
            THEM.has_cards(Zone::Hand, 0),
            Player(P2).has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("A second Dark Deal counts only the cards discarded as it resolves")
        .battlefield(P0, &[SWAMP; 6])
        .hand(P0, &[DEAL, PLAINS, PLAINS])
        .hand(P1, &[PLAINS, PLAINS, PLAINS])
        .library(P0, &[DEAL, ISLAND])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(DEAL),
            Resolve,
            ME.has(Zone::Hand, DEAL, 1),
            THEM.has_cards(Zone::Hand, 2),
            ME.casts(DEAL),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            THEM.has_cards(Zone::Hand, 1),
        ]),
];

// Declining the alternative still matters when all three cards have the same name.
// The player chooses how many to discard without needing to choose which copies.
const RESEARCH: &str = names::COMPULSIVE_RESEARCH;
const DECLINE: &[Scenario] = &[Scenario::new("Discard two identical lands instead of one")
    .battlefield(P0, &[ISLAND; 3])
    .hand(P0, &[RESEARCH])
    .library(P0, &[ISLAND; 3])
    .actions(&[
        ME.casts(RESEARCH),
        ME.targets_player(ME),
        Resolve,
        ME.no(),
        ME.has_cards(Zone::Hand, 1),
        ME.has(Zone::Graveyard, ISLAND, 2),
    ])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(DEAL, SCENARIOS), (RESEARCH, DECLINE)];
