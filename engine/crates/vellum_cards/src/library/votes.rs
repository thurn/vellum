//! Votes ([CR 701.38a]): "To vote, each player, starting with a specified player and proceeding in
//! turn order, chooses one of those choices."
//!
//! [CR 701.38a]: https://yawgatog.com/resources/magic-rules/#R70138a

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{Player, Resolve};

use crate::names;

const JUDGMENT: &str = names::COUNCILS_JUDGMENT;
const BEARS: &str = names::GRIZZLY_BEARS;
const HILL_GIANT: &str = names::HILL_GIANT;
const ORNITHOPTER: &str = names::ORNITHOPTER;
const TEMPEST: &str = names::FATEFUL_TEMPEST;
const PAST: u8 = 0;
const PRESENT: u8 = 1;

/// Three players vote, the caster first and the others in turn order, on the turn of a player
/// who did not start the game. Two past votes mill two cards, whose mana values add up to 3, and
/// each opponent is dealt that much. The present vote exiles the card under them.
const THREE_VOTERS: &[Scenario] =
    &[
        Scenario::new("three players vote in turn order from the caster of Fateful Tempest")
            .seats(3)
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P1, &[names::MOUNTAIN; 3])
            .hand(P1, &[TEMPEST])
            .library(
                P1,
                &[
                    names::GRIZZLY_BEARS,
                    names::LIGHTNING_BOLT,
                    names::FOREST,
                    names::ISLAND,
                ],
            )
            .interaction(&[names::LIGHTNING_BOLT])
            .actions(&[
                Player(P1).casts(TEMPEST),
                Resolve,
                Player(P1).chooses_number(PAST),
                Player(P2).chooses_number(PRESENT),
                Player(P0).chooses_number(PAST),
                Player(P1).has(Zone::Graveyard, names::GRIZZLY_BEARS, 1),
                Player(P1).has(Zone::Graveyard, names::LIGHTNING_BOLT, 1),
                Player(P1).has(Zone::Exile, names::FOREST, 1),
                Player(P0).life(17),
                Player(P1).life(20),
                Player(P2).life(17),
            ]),
    ];

/// "Each player votes for a nonland permanent you don't control. Exile each permanent with the most
/// votes or tied for most votes."
const FOR_PERMANENTS: &[Scenario] = &[
    Scenario::new("Council's Judgment exiles each of two permanents tied for most votes")
        .battlefield(P0, &[names::PLAINS; 3])
        .hand(P0, &[JUDGMENT])
        .battlefield(P1, &[BEARS, HILL_GIANT, ORNITHOPTER])
        .actions(&[
            Player(P0).casts(JUDGMENT),
            Resolve,
            Player(P0).picks(BEARS),
            Player(P1).picks(ORNITHOPTER),
            Player(P1).has(Zone::Exile, BEARS, 1),
            Player(P1).has(Zone::Exile, ORNITHOPTER, 1),
            Player(P1).controls(HILL_GIANT, 1),
        ]),
    Scenario::new("Council's Judgment exiles the one permanent that two of three players name")
        .seats(3)
        .battlefield(P0, &[names::PLAINS; 3])
        .hand(P0, &[JUDGMENT])
        .battlefield(P1, &[BEARS, HILL_GIANT])
        .battlefield(P2, &[ORNITHOPTER])
        .actions(&[
            Player(P0).casts(JUDGMENT),
            Resolve,
            Player(P0).picks(HILL_GIANT),
            Player(P1).picks(ORNITHOPTER),
            Player(P2).picks(HILL_GIANT),
            Player(P1).has(Zone::Exile, HILL_GIANT, 1),
            Player(P1).controls(BEARS, 1),
            Player(P2).controls(ORNITHOPTER, 1),
        ]),
];

/// This module's scenarios by the card that has the ability, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(TEMPEST, THREE_VOTERS), (JUDGMENT, FOR_PERMANENTS)];
