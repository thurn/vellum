//! "Detain target creature" ([CR 701.35a]), a pile with cards of the library that is cloaked and
//! enters tapped ([CR 701.24a]), and "a Saga card and/or a land card from among them": with Tax
//! Collector, Become Anonymous and Eivor, Wolf-Kissed.
//!
//! [CR 701.24a]: https://yawgatog.com/resources/magic-rules/#R70124a
//! [CR 701.35a]: https://yawgatog.com/resources/magic-rules/#R70135a

use vellum_card::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const TAX: &str = names::TAX_COLLECTOR;
const ANONYMOUS: &str = names::BECOME_ANONYMOUS;
const EIVOR: &str = names::EIVOR_WOLF_KISSED;
const BENALIA: &str = names::HISTORY_OF_BENALIA;
const URZA: &str = names::URZAS_SAGA;
const PINGER: &str = names::PRODIGAL_PYROMANCER;
const BEARS: &str = names::GRIZZLY_BEARS;
const OGRE: &str = names::GRAY_OGRE;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const SWAMP: &str = names::SWAMP;

/// The second mode, Arrest.
const ARREST: Action = ME.answers(DecisionKind::Mode, Pick::Number { n: 1 });

/// "Until your next turn, that creature can't attack or block and its activated abilities can't
/// be activated."
pub const DETAINED: &[Scenario] = &[
    Scenario::new("A detained creature's abilities can't be activated until your next turn")
        .interaction(&[PINGER])
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[TAX])
        .battlefield(P1, &[PINGER])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(TAX),
            Resolve,
            ARREST,
            Resolve,
            ME.passes(),
            THEM.can_activate(PINGER, false),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            THEM.can_activate(PINGER, true),
        ]),
    Scenario::new("A detained creature can't block")
        .battlefield(P0, &[PLAINS, PLAINS, BEARS])
        .hand(P0, &[TAX])
        .battlefield(P1, &[OGRE])
        .actions(&[
            ME.casts(TAX),
            Resolve,
            ARREST,
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            ME.controls(BEARS, 1),
            THEM.controls(OGRE, 1),
        ]),
    Scenario::new("A detained creature can't attack on its controller's turn")
        .battlefield(P0, &[PLAINS, PLAINS])
        .hand(P0, &[TAX])
        .battlefield(P1, &[OGRE, BEARS])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(TAX),
            Resolve,
            ARREST,
            ME.targets(OGRE),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // Done and the Bears.
            THEM.deciding(DecisionKind::Attacker, 2),
        ]),
];

/// "Exile target nontoken creature you own and the top two cards of your library in a face-down
/// pile, shuffle that pile, then cloak those cards. They enter tapped."
pub const ANONYMOUS_PILES: &[Scenario] = &[
    Scenario::new("Become Anonymous cloaks a creature and two library cards, all tapped")
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, BEARS])
        .hand(P0, &[ANONYMOUS])
        .library(P0, &[OGRE, SWAMP, FOREST])
        .actions(&[
            ME.casts(ANONYMOUS),
            Resolve,
            ME.face_down(BEARS, 1),
            ME.face_down(OGRE, 1),
            ME.face_down(SWAMP, 1),
            ME.tapped(BEARS, 1),
            ME.tapped(OGRE, 1),
            ME.tapped(SWAMP, 1),
            ME.has_cards(Zone::Library, 1),
        ]),
    Scenario::new("Become Anonymous cloaks the one card of a library with the creature")
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, BEARS])
        .hand(P0, &[ANONYMOUS])
        .library(P0, &[OGRE])
        .actions(&[
            ME.casts(ANONYMOUS),
            Resolve,
            ME.face_down(BEARS, 1),
            ME.face_down(OGRE, 1),
            ME.tapped(BEARS, 1),
            ME.tapped(OGRE, 1),
            ME.has_cards(Zone::Library, 0),
        ]),
];

const HIT: [Action; 4] = [
    ME.passes(),
    ME.attacks_with(EIVOR),
    advance_to(1, TurnStep::CombatDamage),
    Resolve,
];

/// "Whenever Eivor deals combat damage to a player, you mill that many cards. You may put a Saga
/// card and/or a land card from among them onto the battlefield."
pub const ONE_OF_EACH: &[Scenario] = &[
    Scenario::new("Eivor puts a Saga card and a land card from among those milled")
        .battlefield(P0, &[EIVOR])
        .interaction(&[BENALIA])
        .library(
            P0,
            &[
                BENALIA, BENALIA, PLAINS, FOREST, BEARS, BEARS, BEARS, ISLAND,
            ],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            HIT[0],
            HIT[1],
            HIT[2],
            HIT[3],
            ME.picks_up_to(BENALIA),
            ME.picks_up_to(PLAINS),
            ME.controls(BENALIA, 1),
            ME.controls(PLAINS, 1),
            ME.has(Zone::Graveyard, FOREST, 1),
            ME.has(Zone::Graveyard, BENALIA, 1),
            ME.tapped(PLAINS, 0),
            ME.has_cards(Zone::Library, 1),
        ]),
    Scenario::new("Eivor takes a Saga land for one kind and another land too")
        .battlefield(P0, &[EIVOR])
        .interaction(&[URZA, BENALIA])
        .library(
            P0,
            &[URZA, BENALIA, FOREST, PLAINS, BEARS, BEARS, BEARS, ISLAND],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            HIT[0],
            HIT[1],
            HIT[2],
            HIT[3],
            ME.picks_up_to(URZA),
            ME.picks_up_to(FOREST),
            ME.controls(URZA, 1),
            ME.controls(FOREST, 1),
            ME.has(Zone::Graveyard, BENALIA, 1),
        ]),
    Scenario::new("Eivor takes one of two land cards with no Saga card milled")
        .battlefield(P0, &[EIVOR])
        .library(
            P0,
            &[PLAINS, FOREST, BEARS, BEARS, BEARS, BEARS, BEARS, ISLAND],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            HIT[0],
            HIT[1],
            HIT[2],
            HIT[3],
            ME.picks_up_to(PLAINS),
            ME.controls(PLAINS, 1),
            ME.controls(FOREST, 0),
            ME.has(Zone::Graveyard, FOREST, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TAX, DETAINED),
    (ANONYMOUS, ANONYMOUS_PILES),
    (EIVOR, ONE_OF_EACH),
];
