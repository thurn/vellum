//! "Target player or planeswalker and each creature that player or that planeswalker's controller
//! controls" ([`vellum_card::Recipients::TargetAndCreatures`]). A planeswalker's controller is not
//! dealt damage with it, and a target gone by the resolution leaves the creatures alone too
//! ([CR 608.2b](https://yawgatog.com/resources/magic-rules/#R6082b)).

use vellum_card::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const CHANDRA: &str = names::CHANDRA_PYROGENIUS;
/// Loyalty 3.
const JACE: &str = names::JACE_BELEREN;
const SAMBAR: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const BOOMERANG: &str = names::BOOMERANG;
const CONFISCATE: &str = names::CONFISCATE;

/// Chandra's last ability.
const ULTIMATE: u8 = 2;

const READY: Scenario = Scenario::new("ready").permanents(
    P0,
    &[
        Permanent::new(CHANDRA).counters(CounterKind::Loyalty, 11),
        Permanent::new(SAMBAR),
    ],
);

const TWO_SEATS: &[Scenario] = &[
    READY
        .titled("Chandra deals damage to a player and each creature they control")
        .interaction(&[JACE])
        .battlefield(P1, &[JACE, BEARS, names::SERRA_ANGEL])
        .actions(&[
            ME.activates(CHANDRA, ULTIMATE),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(14),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Graveyard, names::SERRA_ANGEL, 1),
            THEM.has_loyalty(JACE, 3),
            ME.controls(SAMBAR, 1),
        ]),
    READY
        .titled("Chandra deals damage to a planeswalker and its controller's creatures")
        .interaction(&[JACE])
        .battlefield(P1, &[JACE, BEARS])
        .actions(&[
            ME.activates(CHANDRA, ULTIMATE),
            ME.targets(JACE),
            Resolve,
            THEM.life(20),
            THEM.has(Zone::Graveyard, JACE, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.controls(SAMBAR, 1),
        ]),
    READY
        .titled("Chandra deals no damage once the targeted planeswalker has left")
        .interaction(&[BOOMERANG, JACE])
        .battlefield(P1, &[JACE, BEARS, names::ISLAND, names::ISLAND])
        .hand(P1, &[BOOMERANG])
        .actions(&[
            ME.activates(CHANDRA, ULTIMATE),
            ME.targets(JACE),
            THEM.casts(BOOMERANG),
            THEM.targets(JACE),
            Resolve,
            THEM.has(Zone::Hand, JACE, 1),
            THEM.controls(BEARS, 1),
            THEM.life(20),
        ]),
];

/// P2 has taken P1's planeswalker, so the creatures dealt damage are P2's.
const THREE_SEATS: &[Scenario] = &[
    POD.titled("Chandra deals damage to the creatures of who controls a stolen planeswalker")
        .interaction(&[JACE, CONFISCATE, ADELINE, URZA, REKI])
        .at(3, P2, TurnStep::PrecombatMain)
        .permanents(
            P0,
            &[Permanent::new(CHANDRA).counters(CounterKind::Loyalty, 11)],
        )
        .library(P0, &[names::PLAINS; 2])
        .battlefield(P1, &[JACE, BEARS])
        .battlefield(
            P2,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                SAMBAR,
            ],
        )
        .hand(P2, &[CONFISCATE])
        .actions(&[
            Player(P2).casts(CONFISCATE),
            Player(P2).targets(JACE),
            Resolve,
            Player(P2).controls(JACE, 1),
            Player(P2).passes(),
            Player(P2).done_attacking(),
            advance_to(4, TurnStep::PrecombatMain),
            Player(P0).activates(CHANDRA, ULTIMATE),
            Player(P0).targets(JACE),
            Resolve,
            Player(P1).has(Zone::Graveyard, JACE, 1),
            Player(P2).has(Zone::Graveyard, SAMBAR, 1),
            Player(P1).controls(BEARS, 1),
            Player(P1).life(40),
            Player(P2).life(40),
        ]),
    POD.titled("Chandra leaves the creatures of an opponent she did not target")
        .interaction(&[ADELINE, URZA, REKI])
        .permanents(
            P0,
            &[Permanent::new(CHANDRA).counters(CounterKind::Loyalty, 11)],
        )
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[SAMBAR])
        .actions(&[
            Player(P0).activates(CHANDRA, ULTIMATE),
            Player(P0).targets_player(Player(P1)),
            Resolve,
            Player(P1).life(34),
            Player(P1).has(Zone::Graveyard, BEARS, 1),
            Player(P2).controls(SAMBAR, 1),
            Player(P2).life(40),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(CHANDRA, TWO_SEATS), (CHANDRA, THREE_SEATS)];
