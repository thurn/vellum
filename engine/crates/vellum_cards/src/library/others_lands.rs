//! Tapping lands that another player controls for mana ([CR 106.12]), as Piracy lets a player do:
//! who pays what the land's mana ability costs and does, and who adds the mana that an ability adds
//! "whenever [it] is tapped for mana".
//!
//! [CR 106.12]: https://yawgatog.com/resources/magic-rules/#R10612

use vellum_engine::card::{Colors, ManaColor};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

const PIRACY: &str = names::PIRACY;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const WASTES: &str = names::ADARKAR_WASTES;

const SCENARIOS: &[Scenario] = &[
    // "Its controller adds" is the player whose land it is, and "you" in the land's own ability is
    // the player who activated it.
    Scenario::new("Wild Growth's mana goes to the controller of a land that Piracy taps")
        .interaction(&[names::WILD_GROWTH])
        .battlefield(P0, &[ISLAND, ISLAND, FOREST])
        .hand(P0, &[PIRACY, names::WILD_GROWTH])
        .battlefield(P1, &[names::SWAMP])
        .actions(&[
            ME.casts(names::WILD_GROWTH),
            ME.targets(names::SWAMP),
            Resolve,
            ME.casts(PIRACY),
            Resolve,
            ME.activates(names::SWAMP, 0),
            ME.mana(ManaColor::Black, 1),
            ME.mana(ManaColor::Green, 0),
            THEM.mana(ManaColor::Green, 1),
            THEM.tapped(names::SWAMP, 1),
        ]),
    Scenario::new("Adarkar Wastes hurts the player who taps it by Piracy")
        .interaction(&[WASTES])
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[PIRACY])
        .battlefield(P1, &[WASTES])
        .actions(&[
            ME.casts(PIRACY),
            Resolve,
            ME.activates(WASTES, 1),
            ME.chooses_color(Colors::WHITE),
            ME.mana(ManaColor::White, 1),
            ME.life(19),
            THEM.life(20),
        ]),
    Scenario::new("Piracy taps the lands of each of two opponents")
        .seats(3)
        .battlefield(P0, &[ISLAND, ISLAND])
        .hand(P0, &[PIRACY])
        .battlefield(P1, &[FOREST])
        .battlefield(P2, &[names::MOUNTAIN])
        .actions(&[
            ME.casts(PIRACY),
            Resolve,
            ME.activates(FOREST, 0),
            ME.activates(names::MOUNTAIN, 0),
            ME.mana(ManaColor::Green, 1),
            ME.mana(ManaColor::Red, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(PIRACY, SCENARIOS)];
