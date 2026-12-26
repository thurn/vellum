//! Two exceptions that cover only the spell or the targets their text names:
//! - Banefire: with an X of 5 or more, that spell can't be countered and its damage can't be
//!   prevented ([CR 107.3a], [CR 615.12]).
//! - Detection Tower: until end of turn, hexproof doesn't keep its controller from targeting
//!   opponents and creatures they control ([CR 702.11]).
//!
//! [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
//! [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
//! [CR 702.11]: https://yawgatog.com/resources/magic-rules/#R70211

use vellum_scenario::P2;
use vellum_scenario::prelude::{DecisionKind, ME, P0, P1, Resolve, Scenario, THEM, TurnStep, Zone};
use vellum_scenario_types::{Player, advance_to};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use super::opponent_rules::castable;
use crate::{names, props};

const BANEFIRE: &str = names::BANEFIRE;
const TOWER: &str = names::DETECTION_TOWER;

const BEAR: &str = props::VANILLA.card;
const BELIEVER: &str = names::TRUE_BELIEVER;
const BOLT: &str = names::LIGHTNING_BOLT;
const COUNTER: &str = names::COUNTERSPELL;
const FANATIC: &str = names::MOGG_FANATIC;
const HEALER: &str = names::SAMITE_HEALER;
const LEYLINE: &str = names::LEYLINE_OF_SANCTITY;
const MURDER: &str = names::MURDER;
const MUTAVAULT: &str = names::MUTAVAULT;
const POSITION: &str = names::PRIVILEGED_POSITION;
const RAIN: &str = names::STONE_RAIN;
const TWINCAST: &str = names::TWINCAST;
const URIL: &str = names::URIL_THE_MISTSTALKER;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;

/// Seven Mountains, enough for an X of 5 and then Lightning Bolt.
const fn burning(name: &'static str) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[MOUNTAIN; 7])
        .hand(P0, &[BANEFIRE])
}

pub const BANEFIRE_SCENARIOS: &[Scenario] = &[
    // Counterspell may target it. It resolves and does nothing, and then Banefire resolves.
    burning("Counterspell doesn't counter Banefire with an X of 5")
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(BANEFIRE),
            ME.x(5),
            ME.targets_player(THEM),
            THEM.casts(COUNTER),
            Resolve,
            THEM.has(Zone::Graveyard, COUNTER, 1),
            THEM.life(15),
        ]),
    burning("Counterspell counters Banefire with an X of 4")
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(BANEFIRE),
            ME.x(4),
            ME.targets_player(THEM),
            THEM.casts(COUNTER),
            ME.has(Zone::Graveyard, BANEFIRE, 1),
            THEM.life(20),
        ]),
    // "Existing damage prevention shields won't be reduced by damage that can't be prevented" (CR
    // 615.12), so the shield still prevents 1 of the damage from Lightning Bolt.
    burning("Banefire with an X of 5 leaves a shield for another source")
        .interaction(&[HEALER, BOLT])
        .hand(P0, &[BANEFIRE, BOLT])
        .battlefield(P1, &[HEALER])
        .actions(&[
            ME.casts(BANEFIRE),
            ME.x(5),
            ME.targets_player(THEM),
            ME.passes(),
            THEM.activates(HEALER, 0),
            THEM.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(15),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(13),
        ]),
    burning("A shield prevents damage from Banefire with an X of 4")
        .interaction(&[HEALER])
        .battlefield(P1, &[HEALER])
        .actions(&[
            ME.casts(BANEFIRE),
            ME.x(4),
            ME.targets_player(THEM),
            THEM.activates(HEALER, 0),
            THEM.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    // A copy has the X of the spell it copies (see CR 707.10).
    burning("The damage of a copy of Banefire with an X of 5 can't be prevented")
        .interaction(&[HEALER, TWINCAST])
        .battlefield(
            P0,
            &[
                HEALER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[TWINCAST])
        .actions(&[
            ME.casts(BANEFIRE),
            ME.x(5),
            ME.targets_player(THEM),
            ME.passes(),
            THEM.casts(TWINCAST),
            Resolve,
            THEM.targets_player(ME),
            ME.activates(HEALER, 0),
            ME.targets_player(ME),
            Resolve,
            Resolve,
            ME.life(15),
            Resolve,
            THEM.life(15),
        ]),
    // "If all its targets, for every instance of the word "target," are now illegal, the spell or
    // ability doesn't resolve" (CR 608.2b), and nothing counters it.
    burning("Banefire with an X of 5 whose only target is gone does nothing")
        .interaction(&[FANATIC])
        .battlefield(P1, &[FANATIC])
        .actions(&[
            ME.casts(BANEFIRE),
            ME.x(5),
            ME.targets(FANATIC),
            THEM.activates(FANATIC, 0),
            THEM.targets_player(ME),
            Resolve,
            ME.life(19),
            ME.has(Zone::Graveyard, BANEFIRE, 1),
            THEM.life(20),
        ]),
];

pub const TOWER_SCENARIOS: &[Scenario] = &[
    Scenario::new("Detection Tower lets a spell target an opponent with hexproof")
        .interaction(&[LEYLINE, BOLT])
        .battlefield(P0, &[TOWER, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[LEYLINE])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.activates(TOWER, 1),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("Detection Tower lets a spell target a creature with hexproof this turn only")
        .interaction(&[URIL, MURDER, BOLT])
        .battlefield(P0, &[TOWER, MOUNTAIN, SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[URIL])
        .hand(P0, &[MURDER, BOLT])
        .actions(&[
            castable(ME, Zone::Hand, MURDER, false),
            ME.activates(TOWER, 1),
            Resolve,
            castable(ME, Zone::Hand, MURDER, true),
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            castable(ME, Zone::Hand, BOLT, true),
            castable(ME, Zone::Hand, MURDER, false),
        ]),
    Scenario::new("A spell cast with Detection Tower resolves on a creature with hexproof")
        .interaction(&[URIL, MURDER])
        .battlefield(P0, &[TOWER, SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[URIL, BEAR])
        .hand(P0, &[MURDER])
        .actions(&[
            ME.activates(TOWER, 1),
            Resolve,
            ME.casts(MURDER),
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(URIL),
            Resolve,
            THEM.has(Zone::Graveyard, URIL, 1),
        ]),
    // Privileged Position gives both lands of its controller hexproof. The Tower and the
    // Mountains, tapped and untapped, can be targets too, and the Plains can't.
    Scenario::new("Detection Tower covers a land only while it is a creature")
        .interaction(&[POSITION, MUTAVAULT, RAIN])
        .battlefield(P0, &[TOWER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[POSITION, MUTAVAULT, names::PLAINS])
        .hand(P0, &[RAIN])
        .actions(&[
            ME.activates(TOWER, 1),
            THEM.activates(MUTAVAULT, 1),
            Resolve,
            Resolve,
            ME.casts(RAIN),
            ME.deciding(DecisionKind::Target, 4),
            ME.targets(MUTAVAULT),
            Resolve,
            THEM.has(Zone::Graveyard, MUTAVAULT, 1),
        ]),
    // True Believer gives its controller shroud. Only it and the caster can be targets.
    Scenario::new("Detection Tower doesn't let a spell target a player with shroud")
        .interaction(&[BELIEVER, BOLT])
        .battlefield(P0, &[TOWER, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BELIEVER])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.activates(TOWER, 1),
            Resolve,
            ME.casts(BOLT),
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(BELIEVER),
            Resolve,
            THEM.has(Zone::Graveyard, BELIEVER, 1),
        ]),
    POD.titled("Detection Tower lets no other player target a creature with hexproof")
        .interaction(&[URIL, MURDER, BOLT, ADELINE, URZA, REKI])
        .battlefield(P0, &[TOWER, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[URIL])
        .battlefield(P2, &[MOUNTAIN, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER, BOLT])
        .hand(P2, &[MURDER, BOLT])
        .actions(&[
            Player(P0).activates(TOWER, 1),
            Resolve,
            castable(Player(P0), Zone::Hand, MURDER, true),
            Player(P0).casts(BOLT),
            Player(P0).targets_player(Player(P1)),
            Player(P0).passes(),
            // The third player has priority and could cast Lightning Bolt.
            castable(Player(P2), Zone::Hand, BOLT, true),
            castable(Player(P2), Zone::Hand, MURDER, false),
            Resolve,
            Player(P1).life(37),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(BANEFIRE, BANEFIRE_SCENARIOS), (TOWER, TOWER_SCENARIOS)];
