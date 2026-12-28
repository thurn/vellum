//! Hone counters on Equipment ([CR 122.1j]): "A hone counter on an Equipment gives +1/+0 to any
//! creature that Equipment is attached to." The counter gives the power, so it does so on an
//! Equipment that says nothing about hone counters.
//!
//! [CR 122.1j]: https://yawgatog.com/resources/magic-rules/#R1221j

use vellum_card::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const STING: &str = names::STING_BILBOS_SWORD;
const DWALIN: &str = names::DWALIN_WEAPONMASTER;
/// "Equipped creature gets +1/+1", with equip {1}.
const BLADE: &str = props::EQUIPMENT.card;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const DISENCHANT: &str = names::DISENCHANT;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
/// The third player.
const OTHER: Player = Player(P2);

const STINGS: &[Scenario] = &[
    Scenario::new("Sting gets a hone counter for each creature an opponent controls")
        .interaction(&[DISENCHANT])
        .battlefield(P0, &[BEARS, GIANT, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[STING])
        .battlefield(P1, &[BEARS, GIANT, PLAINS, PLAINS])
        .hand(P1, &[DISENCHANT])
        .actions(&[
            ME.casts(STING),
            Resolve,
            ME.target_count(1),
            ME.targets(BEARS),
            Resolve,
            ME.counters(STING, CounterKind::Hone, 2),
            ME.pt(BEARS, 4, 2),
            // The power goes with the Equipment as it moves.
            ME.activates(STING, 1),
            ME.targets(GIANT),
            Resolve,
            ME.pt(BEARS, 2, 2),
            ME.pt(GIANT, 5, 3),
            // It ends as the Equipment leaves the battlefield.
            ME.passes(),
            THEM.casts(DISENCHANT),
            ME.has(Zone::Graveyard, STING, 1),
            ME.pt(GIANT, 3, 3),
        ]),
    Scenario::new("Sting that is attached to nothing gives its hone counters' power to nothing")
        .battlefield(P0, &[BEARS, ISLAND, ISLAND])
        .hand(P0, &[STING])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.casts(STING),
            Resolve,
            ME.target_count(0),
            Resolve,
            ME.counters(STING, CounterKind::Hone, 1),
            ME.pt(BEARS, 2, 2),
        ]),
    Scenario::new("Sting counts the creatures of the one opponent it targets")
        .seats(3)
        .battlefield(P0, &[BEARS, ISLAND, ISLAND])
        .hand(P0, &[STING])
        .battlefield(P1, &[GIANT])
        .battlefield(P2, &[BEARS, BEARS, GIANT])
        .actions(&[
            ME.casts(STING),
            Resolve,
            ME.targets_player(OTHER),
            ME.target_count(1),
            Resolve,
            ME.counters(STING, CounterKind::Hone, 3),
            ME.pt(BEARS, 5, 2),
        ]),
];

const DWALINS: &[Scenario] = &[
    Scenario::new("Dwalin hones an Equipment that says nothing about hone counters")
        .interaction(&[STING])
        .battlefield(
            P0,
            &[
                BEARS, BLADE, STING, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[DWALIN])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .library(P1, &[MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.activates(BLADE, 1),
            Resolve,
            ME.pt(BEARS, 3, 3),
            ME.activates(STING, 1),
            Resolve,
            ME.pt(BEARS, 3, 3),
            // One counter on each of the two Equipment gives the Bears +2/+0.
            ME.casts(DWALIN),
            Resolve,
            Resolve,
            ME.counters(BLADE, CounterKind::Hone, 1),
            ME.counters(STING, CounterKind::Hone, 1),
            ME.pt(BEARS, 5, 3),
            ME.pt(DWALIN, 2, 1),
        ]),
    Scenario::new("Dwalin attacks and hones the Equipment that a creature already wears")
        .battlefield(P0, &[DWALIN, BLADE, MOUNTAIN, MOUNTAIN])
        .library(P0, &[MOUNTAIN, MOUNTAIN])
        .library(P1, &[MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.activates(BLADE, 1),
            Resolve,
            ME.pt(DWALIN, 3, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(DWALIN),
            advance_to(1, TurnStep::DeclareAttackers),
            Resolve,
            ME.pt(DWALIN, 4, 2),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(16),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(STING, STINGS), (DWALIN, DWALINS)];
