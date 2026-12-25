//! "Whenever an instant or sorcery spell you control that targets only a single creature deals
//! damage to that creature" ([`vellum_card::DealtTo::SoleTarget`]).

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::names;

pub const IMODANE: &str = names::IMODANE_THE_PYROHAMMER;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const BOLT: &str = names::LIGHTNING_BOLT;
const FIRE: &str = names::FIRE_ICE;
const SORCERER: &str = names::PRODIGAL_SORCERER;
const PYROCLASM: &str = names::PYROCLASM;
const COPIER: &str = names::REVERBERATE;
const MOUNTAIN: &str = names::MOUNTAIN;

/// The spell's targets are counted as chosen ([CR 115.9c]): it "checks the number of different
/// objects or players that were chosen as targets of that spell or ability when it was put on the
/// stack", not those that are still legal. The amount is all the damage dealt, more than the
/// creature's toughness included, and the creature may have died of it.
///
/// [CR 115.9c]: https://yawgatog.com/resources/magic-rules/#R1159c
pub const TO_ITS_SOLE_TARGET: &[Scenario] = &[
    Scenario::new("Imodane deals an opponent all the damage a spell deals its only target")
        .interaction(&[BOLT])
        .battlefield(P0, &[IMODANE, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            stack(1),
            Resolve,
            THEM.life(17),
            ME.life(20),
        ]),
    Scenario::new("Imodane ignores a spell that targets a player and one that targets nothing")
        .interaction(&[BOLT, PYROCLASM])
        .battlefield(P0, &[IMODANE, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[BOLT, PYROCLASM])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            stack(0),
            ME.casts(PYROCLASM),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            stack(0),
            THEM.life(17),
        ]),
    Scenario::new("Imodane counts a creature of two targets for nothing, and one of one for 2")
        .interaction(&[FIRE])
        .battlefield(P0, &[IMODANE, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEARS, GIANT])
        .hand(P0, &[FIRE, FIRE])
        .actions(&[
            ME.casts(FIRE),
            ME.target_count(2),
            ME.targets(BEARS),
            ME.targets(GIANT),
            Resolve,
            stack(0),
            THEM.life(20),
            ME.casts(FIRE),
            ME.target_count(1),
            ME.targets(GIANT),
            Resolve,
            stack(1),
            Resolve,
            THEM.life(18),
        ]),
    Scenario::new("Imodane ignores the damage of a creature and of an opponent's spell")
        .interaction(&[SORCERER, BOLT])
        .battlefield(P0, &[IMODANE, SORCERER])
        .battlefield(P1, &[GIANT, MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.activates(SORCERER, 0),
            ME.targets(GIANT),
            Resolve,
            stack(0),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(GIANT),
            THEM.has(Zone::Graveyard, GIANT, 1),
            stack(0),
            THEM.life(20),
        ]),
    Scenario::new("Imodane counts a copy of a spell and the spell itself")
        .interaction(&[BOLT, COPIER])
        .battlefield(P0, &[IMODANE, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEARS, GIANT])
        .hand(P0, &[BOLT, COPIER])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            ME.casts(COPIER),
            Resolve,
            ME.targets(GIANT),
            Resolve,
            THEM.has(Zone::Graveyard, GIANT, 1),
            stack(2),
            Resolve,
            THEM.life(17),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            stack(1),
            Resolve,
            THEM.life(14),
        ]),
];
