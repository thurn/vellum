//! Flipping a permanent onto the battlefield.

use vellum_card::throw::Release;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names;

const ORB: &str = names::CHAOS_ORB;
const TREASURE: &str = "Treasure Token";
const READY: Scenario = Scenario::new("Ready to flip").battlefield(P0, &[ORB, names::PLAINS]);
// At 500 mm/s the card makes exactly one turn and lands at the center
// of the mat, across the gap when the mat has two cards.
const CENTER: Release = Release {
    x: 0,
    y: 7500,
    vx: 0,
    vy: -500,
    yaw: 0,
};

const THROWS: &[Scenario] = &[
    Scenario::new("Two mana cast the artifact")
        .hand(P0, &[ORB])
        .battlefield(P0, &[names::PLAINS; 3])
        .actions(&[
            ME.casts(ORB),
            Resolve,
            ME.controls(ORB, 1),
            ME.tapped(names::PLAINS, 2),
        ]),
    READY
        .titled("Removing the artifact leaves nothing to flip")
        .interaction(&[names::DISENCHANT])
        .hand(P1, &[names::DISENCHANT])
        .battlefield(P1, &[names::PLAINS; 2])
        .actions(&[
            ME.activates(ORB, 0),
            ME.tapped(ORB, 1),
            ME.tapped(names::PLAINS, 1),
            THEM.casts(names::DISENCHANT),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, ORB, 1),
            THEM.controls(names::PLAINS, 2),
            ME.controls(names::PLAINS, 1),
            stack(0),
        ]),
    READY
        .titled("The flip touches two permanents")
        .battlefield(P1, &[names::ISLAND, names::FOREST])
        .throws(&[CENTER])
        .actions(&[
            ME.activates(ORB, 0),
            Resolve,
            ME.chooses_player(THEM),
            ME.picks(names::ISLAND),
            ME.chooses_number(0),
            THEM.has(Zone::Graveyard, names::ISLAND, 1),
            THEM.has(Zone::Graveyard, names::FOREST, 1),
            ME.has(Zone::Graveyard, ORB, 1),
        ]),
    READY
        .titled("A token beside the touched card survives")
        .interaction(&[names::J_JONAH_JAMESON])
        .hand(P1, &[names::J_JONAH_JAMESON])
        .permanents(
            P1,
            &[Permanent::token(TREASURE), Permanent::new(names::ISLAND)],
        )
        .throws(&[CENTER])
        .actions(&[
            ME.activates(ORB, 0),
            Resolve,
            ME.chooses_player(THEM),
            ME.chooses_number(0),
            THEM.controls(TREASURE, 1),
            THEM.has(Zone::Graveyard, names::ISLAND, 1),
            ME.has(Zone::Graveyard, ORB, 1),
        ]),
    READY
        .titled("An incomplete flip destroys only the source")
        .battlefield(P1, &[names::ISLAND])
        .throws(&[Release { vy: -499, ..CENTER }])
        .actions(&[
            ME.activates(ORB, 0),
            Resolve,
            ME.chooses_player(THEM),
            ME.chooses_number(0),
            THEM.controls(names::ISLAND, 1),
            ME.has(Zone::Graveyard, ORB, 1),
        ]),
    READY
        .titled("A complete flip that lands on nothing destroys only the source")
        .battlefield(P1, &[names::ISLAND])
        .throws(&[Release {
            x: 100_000,
            ..CENTER
        }])
        .actions(&[
            ME.activates(ORB, 0),
            Resolve,
            ME.chooses_player(THEM),
            ME.chooses_number(0),
            THEM.controls(names::ISLAND, 1),
            ME.has(Zone::Graveyard, ORB, 1),
        ]),
    Scenario::new("The source can regenerate after a complete flip")
        .interaction(&[names::PTERON_GHOST])
        .battlefield(P0, &[ORB, names::PLAINS, names::PTERON_GHOST])
        .battlefield(P1, &[names::FOREST])
        .throws(&[CENTER])
        .actions(&[
            ME.activates(names::PTERON_GHOST, 0),
            Resolve,
            ME.activates(ORB, 0),
            Resolve,
            ME.chooses_player(THEM),
            ME.chooses_number(0),
            THEM.has(Zone::Graveyard, names::FOREST, 1),
            ME.controls(ORB, 1),
            ME.tapped(ORB, 1),
        ]),
    POD.titled("The controller throws onto the second opponent's mat")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[ORB, names::PLAINS])
        .battlefield(P1, &[names::ISLAND])
        .battlefield(P2, &[names::FOREST])
        .throws(&[CENTER])
        .actions(&[
            ME.activates(ORB, 0),
            Resolve,
            ME.chooses_player(Player(P2)),
            ME.chooses_number(0),
            THEM.controls(names::ISLAND, 1),
            Player(P2).has(Zone::Graveyard, names::FOREST, 1),
            ME.has(Zone::Graveyard, ORB, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(ORB, THROWS)];
