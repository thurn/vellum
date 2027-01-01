//! "Target player or planeswalker and each creature that player or that planeswalker's controller
//! controls" ([`vellum_card::Recipients::TargetAndCreatures`]). A planeswalker's controller is not
//! dealt damage with it, and a target gone by the resolution leaves the creatures alone too
//! ([CR 608.2b](https://yawgatog.com/resources/magic-rules/#R6082b)).
//!
//! Also "target player or planeswalker and up to one target creature that player or that
//! planeswalker's controller controls", and three targets dealt different amounts at once.

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Pick, Scenario};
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

/// Loyalty 4.
const PYROMASTER: &str = names::CHANDRA_PYROMASTER;
const SHANDALAR: &str = names::SOUL_OF_SHANDALAR;
const CONE_OF_FLAME: &str = names::CONE_OF_FLAME;
const BOLT: &str = names::LIGHTNING_BOLT;
const I: &str = names::ISLAND;
const M: &str = names::MOUNTAIN;

/// Pyromaster with the loyalty for any of its abilities.
const PYRO: Scenario = Scenario::new("pyromaster").permanents(
    P0,
    &[Permanent::new(PYROMASTER).counters(CounterKind::Loyalty, 8)],
);
const CONE: Scenario = Scenario::new("cone")
    .hand(P0, &[CONE_OF_FLAME])
    .battlefield(P0, &[names::MOUNTAIN; 5]);
/// The card copied and another that could be, among the top ten, and one card below them.
const TEN_AND_ONE: &[&str] = &[
    names::PLAINS,
    BOLT,
    props::SORCERY.card,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::MOUNTAIN,
];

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

/// "Up to one target creature that player or that planeswalker's controller controls"
/// ([`vellum_card::TargetSpec::controlled_with_target`]), dealt damage at the same time as the
/// player or planeswalker ([`vellum_card::DamageInstruction::DealDamageSplit`]).
///
/// With only one creature to choose, the number of targets is the whole choice.
const LINKED: &[Scenario] = &[
    PYRO.titled("Pyromaster damages a player and their creature, which can't block")
        .battlefield(P0, &[SAMBAR])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(PYROMASTER, 0),
            ME.targets_player(THEM),
            ME.target_count(1),
            Resolve,
            THEM.life(19),
            THEM.controls(BEARS, 1),
            ME.passes(),
            ME.attacks_with(SAMBAR),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.controls(SAMBAR, 1),
        ]),
    PYRO.titled("Pyromaster may target no creature")
        .battlefield(P1, &[SAMBAR])
        .actions(&[
            ME.activates(PYROMASTER, 0),
            ME.targets_player(THEM),
            ME.target_count(0),
            Resolve,
            THEM.life(19),
            THEM.controls(SAMBAR, 1),
        ]),
    // The only creature is P1's, so targeting P0 leaves no creature to choose and no question.
    PYRO.titled("Pyromaster may target a player who controls no creature")
        .battlefield(P1, &[SAMBAR])
        .actions(&[
            ME.activates(PYROMASTER, 0),
            ME.targets_player(ME),
            Resolve,
            ME.life(19),
            THEM.life(20),
            THEM.controls(SAMBAR, 1),
        ]),
    PYRO.titled("Pyromaster damages a player whose creature has left")
        .interaction(&[BOOMERANG])
        .battlefield(P1, &[SAMBAR, names::ISLAND, names::ISLAND])
        .hand(P1, &[BOOMERANG])
        .actions(&[
            ME.activates(PYROMASTER, 0),
            ME.targets_player(THEM),
            ME.target_count(1),
            THEM.casts(BOOMERANG),
            THEM.targets(SAMBAR),
            Resolve,
            THEM.life(19),
            THEM.has(Zone::Hand, SAMBAR, 1),
        ]),
    // The creature is still a legal target: the planeswalker's last controller controls it.
    PYRO.titled("Pyromaster damages the creature once the targeted planeswalker has left")
        .interaction(&[BOOMERANG, JACE])
        .battlefield(P1, &[JACE, SAMBAR, names::ISLAND, names::ISLAND])
        .hand(P1, &[BOOMERANG])
        .actions(&[
            ME.activates(PYROMASTER, 0),
            ME.targets(JACE),
            ME.target_count(1),
            THEM.casts(BOOMERANG),
            THEM.targets(JACE),
            Resolve,
            THEM.has(Zone::Hand, JACE, 1),
            THEM.has(Zone::Graveyard, SAMBAR, 1),
            THEM.life(20),
        ]),
    // The creature the copy still names has left, so the copy may move to a player without one.
    PYRO.titled("a copy of Pyromaster's ability moves to a player with no creature")
        .interaction(&[BOOMERANG, names::LITHOFORM_ENGINE])
        .battlefield(P0, &[names::LITHOFORM_ENGINE, M, M])
        .battlefield(P1, &[BEARS, I, I])
        .hand(P1, &[BOOMERANG])
        .actions(&[
            ME.activates(PYROMASTER, 0),
            ME.targets_player(THEM),
            ME.target_count(1),
            ME.activates(names::LITHOFORM_ENGINE, 0),
            THEM.casts(BOOMERANG),
            THEM.targets(BEARS),
            Resolve,
            Resolve,
            ME.targets_player(ME),
            Resolve,
            Resolve,
            ME.life(19),
            THEM.life(19),
        ]),
    // Each instance of the word "target" may choose the same permanent (CR 115.3).
    PYRO.titled("Pyromaster targets a planeswalker creature twice")
        .interaction(&[JACE, names::OPALESCENCE, names::ENCHANTED_EVENING])
        .battlefield(P1, &[JACE, names::OPALESCENCE, names::ENCHANTED_EVENING])
        .actions(&[
            ME.activates(PYROMASTER, 0),
            ME.targets(JACE),
            ME.target_count(1),
            ME.targets(JACE),
            Resolve,
            THEM.has_loyalty(JACE, 1),
        ]),
];

/// The last ability of Pyromaster: one card of the ten is copied three times.
const COPIES: &[Scenario] = &[
    PYRO.titled("Pyromaster casts three copies of one exiled card")
        .interaction(&[BOLT])
        .library(P0, TEN_AND_ONE)
        .battlefield(P1, &[SAMBAR, BEARS])
        .actions(&[
            ME.activates(PYROMASTER, 2),
            Resolve,
            ME.picks(BOLT),
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets(SAMBAR),
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            Resolve,
            THEM.life(17),
            THEM.has(Zone::Graveyard, SAMBAR, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.has_cards(Zone::Exile, 10),
            ME.has(Zone::Exile, BOLT, 1),
            ME.has(Zone::Library, names::MOUNTAIN, 1),
        ]),
    PYRO.titled("Pyromaster casts two of the three copies")
        .interaction(&[BOLT])
        .library(P0, TEN_AND_ONE)
        .actions(&[
            ME.activates(PYROMASTER, 2),
            Resolve,
            ME.picks(BOLT),
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            Resolve,
            Resolve,
            THEM.life(14),
            ME.has_cards(Zone::Exile, 10),
        ]),
];

/// Both of the Soul's abilities, the second from the graveyard.
const SOUL: &[Scenario] = &[
    Scenario::new("Soul of Shandalar damages a planeswalker and its controller's creature")
        .interaction(&[JACE])
        .battlefield(P0, &[SHANDALAR, M, M, M, M, M])
        .battlefield(P1, &[JACE, BEARS])
        .actions(&[
            ME.activates(SHANDALAR, 0),
            ME.targets(JACE),
            ME.target_count(1),
            Resolve,
            THEM.has(Zone::Graveyard, JACE, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(20),
            ME.controls(SHANDALAR, 1),
        ]),
    Scenario::new("Soul of Shandalar is exiled from the graveyard to deal its damage")
        .battlefield(P0, &[M; 5])
        .graveyard(P0, &[SHANDALAR])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(SHANDALAR, 1),
            ME.targets_player(THEM),
            ME.target_count(1),
            ME.has(Zone::Exile, SHANDALAR, 1),
            THEM.life(20),
            Resolve,
            THEM.life(17),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// P2 has taken P1's planeswalker, so the creature that may be chosen beside it is P2's.
const LINKED_SEATS: &[Scenario] = &[POD
    .titled("Pyromaster targets a creature of who controls a stolen planeswalker")
    .interaction(&[JACE, CONFISCATE, ADELINE, URZA, REKI])
    .at(3, P2, TurnStep::PrecombatMain)
    .battlefield(P0, &[PYROMASTER])
    .library(P0, &[names::PLAINS; 2])
    .battlefield(P1, &[JACE, SAMBAR])
    .battlefield(P2, &[I, I, I, I, I, I, BEARS])
    .hand(P2, &[CONFISCATE])
    .actions(&[
        Player(P2).casts(CONFISCATE),
        Player(P2).targets(JACE),
        Resolve,
        Player(P2).controls(JACE, 1),
        Player(P2).passes(),
        Player(P2).done_attacking(),
        advance_to(4, TurnStep::PrecombatMain),
        Player(P0).activates(PYROMASTER, 0),
        Player(P0).targets(JACE),
        // Only P2's Bears may be chosen: P1's creature would be a second candidate and a question.
        Player(P0).target_count(1),
        Resolve,
        Player(P2).has_loyalty(JACE, 2),
        Player(P1).controls(SAMBAR, 1),
        Player(P1).life(40),
        Player(P2).life(40),
    ])];

/// Three different targets, each dealt its own share.
const COUNTED: &[Scenario] = &[
    CONE.titled("Cone of Flame deals three amounts to three targets")
        .battlefield(P1, &[SAMBAR, BEARS])
        .actions(&[
            ME.casts(CONE_OF_FLAME),
            ME.targets(SAMBAR),
            ME.targets(BEARS),
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Graveyard, SAMBAR, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(17),
            ME.life(20),
        ]),
    // Neither missing share goes to the player, who is dealt their own (CR 608.2b).
    CONE.titled("Cone of Flame keeps each share with two of its targets gone")
        .interaction(&[BOOMERANG])
        .battlefield(P1, &[SAMBAR, BEARS, I, I, I, I])
        .hand(P1, &[BOOMERANG; 2])
        .actions(&[
            ME.casts(CONE_OF_FLAME),
            ME.targets_player(THEM),
            ME.targets(SAMBAR),
            ME.targets(BEARS),
            THEM.casts(BOOMERANG),
            THEM.targets(SAMBAR),
            Resolve,
            ME.passes(),
            THEM.casts(BOOMERANG),
            THEM.targets(BEARS),
            Resolve,
            THEM.life(19),
            THEM.has(Zone::Hand, SAMBAR, 1),
            THEM.has(Zone::Hand, BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CHANDRA, TWO_SEATS),
    (CHANDRA, THREE_SEATS),
    (FURY, FURY_TWO_SEATS),
    (FURY, FURY_THREE_SEATS),
    (PYROMASTER, LINKED),
    (PYROMASTER, LINKED_SEATS),
    (PYROMASTER, COPIES),
    (SHANDALAR, SOUL),
    (CONE_OF_FLAME, COUNTED),
];

const FURY: &str = names::CHANDRAS_FURY;
const GIDEON: &str = names::GIDEON_BLACKBLADE;
const LYNX: &str = names::SUNSPINE_LYNX;

const FURY_READY: Scenario = Scenario::new("fury-ready")
    .hand(P0, &[FURY])
    .battlefield(P0, &[M, M, M, M, M, SAMBAR]);

/// Different amounts to the primary target (4) and each creature controlled by that player or
/// that planeswalker's controller (1), dealt in one event
/// ([`vellum_card::DamageInstruction::DamageTargetAndCreatures`]).
const FURY_TWO_SEATS: &[Scenario] = &[
    FURY_READY
        .titled("Chandra's Fury deals 4 to a player and 1 to each creature they control")
        .battlefield(P1, &[SAMBAR, BEARS])
        .actions(&[
            ME.casts(FURY),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
            THEM.has(Zone::Graveyard, SAMBAR, 1),
            THEM.controls(BEARS, 1),
            ME.controls(SAMBAR, 1),
        ]),
    FURY_READY
        .titled("Chandra's Fury deals 4 to a planeswalker and 1 to its controller's creatures")
        .interaction(&[JACE])
        .battlefield(P1, &[JACE, SAMBAR, BEARS])
        .actions(&[
            ME.casts(FURY),
            ME.targets(JACE),
            Resolve,
            THEM.life(20),
            THEM.has(Zone::Graveyard, JACE, 1),
            THEM.has(Zone::Graveyard, SAMBAR, 1),
            THEM.controls(BEARS, 1),
            ME.controls(SAMBAR, 1),
        ]),
    FURY_READY
        .titled("Chandra's Fury deals no damage once the targeted planeswalker has left")
        .interaction(&[BOOMERANG, JACE])
        .battlefield(P1, &[JACE, SAMBAR, I, I])
        .hand(P1, &[BOOMERANG])
        .actions(&[
            ME.casts(FURY),
            ME.targets(JACE),
            THEM.casts(BOOMERANG),
            THEM.targets(JACE),
            Resolve,
            THEM.has(Zone::Hand, JACE, 1),
            THEM.controls(SAMBAR, 1),
            THEM.life(20),
        ]),
    // On its controller's turn, Gideon Blackblade is both a planeswalker and a creature. With
    // Sunspine Lynx stopping damage prevention, Chandra's Fury deals 4 + 1 = 5 damage to Gideon
    // in one event and 0 to its controller.
    Scenario::new("Chandra's Fury hits an animated planeswalker for both 4 and 1")
        .interaction(&[GIDEON, LYNX])
        .at(1, P1, TurnStep::PrecombatMain)
        .hand(P0, &[FURY])
        .battlefield(P0, &[M, M, M, M, M, LYNX])
        .permanents(
            P1,
            &[Permanent::new(GIDEON).counters(CounterKind::Loyalty, 6)],
        )
        .actions(&[
            THEM.passes(),
            ME.casts(FURY),
            ME.targets(GIDEON),
            THEM.has_loyalty(GIDEON, 1),
            THEM.life(20),
        ]),
];

/// P2 steals P1's planeswalker, so the 1 damage hits P2's creatures instead of P1's.
const FURY_THREE_SEATS: &[Scenario] = &[POD
    .titled("Chandra's Fury damages the creatures of who controls a stolen planeswalker")
    .interaction(&[JACE, CONFISCATE, ADELINE, URZA, REKI])
    .at(3, P2, TurnStep::PrecombatMain)
    .hand(P0, &[FURY])
    .battlefield(P0, &[M, M, M, M, M])
    .library(P0, &[names::PLAINS; 2])
    .battlefield(P1, &[JACE, SAMBAR])
    .battlefield(P2, &[I, I, I, I, I, I, SAMBAR])
    .hand(P2, &[CONFISCATE])
    .actions(&[
        Player(P2).casts(CONFISCATE),
        Player(P2).targets(JACE),
        Resolve,
        Player(P2).controls(JACE, 1),
        Player(P2).passes(),
        Player(P0).casts(FURY),
        Player(P0).targets(JACE),
        Player(P1).has(Zone::Graveyard, JACE, 1),
        Player(P2).has(Zone::Graveyard, SAMBAR, 1),
        Player(P1).controls(SAMBAR, 1),
        Player(P1).life(40),
        Player(P2).life(40),
    ])];
