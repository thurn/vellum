//! A ban on casting spells that share a name with the creature an effect returned to its owner's
//! hand ([`vellum_card::Named::FirstTarget`]): whom it stops, which names, and for how long. The
//! names are those the creature had as it last was on the battlefield ([CR 608.2h]).
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_card::{DecisionKind, FaceIx, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use super::multiplayer::POD;
use crate::{names, props};

const MAGE: &str = names::REFLECTOR_MAGE;
const BEARS: &str = props::GREEN_CREATURE.card;
const STEAL: &str = names::CONTROL_MAGIC;
const BOLT: &str = names::LIGHTNING_BOLT;
const UNSUMMON: &str = names::UNSUMMON;
const THREATEN: &str = names::THREATEN;
/// "Create a token that's a copy of target creature you control."
const COUNTERPART: &str = names::CACKLING_COUNTERPART;
const CLONE: &str = names::CLONE;
/// A creature with morph {1}{R}{R}.
const MORPH: &str = names::BATTERING_CRAGHORN;
const DELVER: &str = names::DELVER_OF_SECRETS;
/// "You may cast this card from your graveyard as long as you control a Zombie."
const CRAWLER: &str = names::GRAVECRAWLER;
/// A Zombie with no abilities.
const ZOMBIE: &str = names::WALKING_CORPSE;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

const MANA: &[&str] = &[PLAINS, ISLAND, ISLAND];
const LAST: TurnStep = TurnStep::PrecombatMain;

/// P0 has Reflector Mage and the mana to cast it.
const START: Scenario = Scenario::new("start")
    .battlefield(P0, MANA)
    .hand(P0, &[MAGE])
    .library(P0, &[ISLAND; 4])
    .library(P1, &[ISLAND; 4]);

/// The ban is for the creature's owner alone, on every card of that name, from any zone, until the
/// caster's next turn begins. It is no part of the Mage, which may leave.
pub const STOPPED: &[Scenario] = &[
    START
        .titled("Reflector Mage stops the owner casting that name until your next turn")
        .battlefield(P0, &[PLAINS, ISLAND, ISLAND, FOREST, FOREST])
        .hand(P0, &[MAGE, BEARS])
        .battlefield(P1, &[BEARS, FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            ME.casts(MAGE),
            Resolve,
            Resolve,
            THEM.has(Zone::Hand, BEARS, 2),
            // Another player may cast a spell with the name.
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            advance_to(2, LAST),
            // P1 may pass or play an Island, and cast neither card.
            THEM.deciding(DecisionKind::Priority, 2),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(4, LAST),
            THEM.casts(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
        ]),
    START
        .titled("Reflector Mage's ban outlasts the Mage")
        .interaction(&[BOLT])
        .battlefield(P1, &[BEARS, FOREST, FOREST, MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(MAGE),
            Resolve,
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(MAGE),
            ME.has(Zone::Graveyard, MAGE, 1),
            advance_to(2, LAST),
            THEM.deciding(DecisionKind::Priority, 2),
        ]),
    START
        .titled("Reflector Mage's ban holds for a card cast from a graveyard")
        .interaction(&[CRAWLER, ZOMBIE])
        .battlefield(P0, &[PLAINS, ISLAND, ISLAND])
        .battlefield(P1, &[CRAWLER, ZOMBIE, SWAMP])
        .graveyard(P1, &[CRAWLER])
        .actions(&[
            ME.casts(MAGE),
            Resolve,
            ME.targets(CRAWLER),
            Resolve,
            THEM.has(Zone::Hand, CRAWLER, 1),
            advance_to(2, LAST),
            THEM.deciding(DecisionKind::Priority, 2),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(4, LAST),
            // Pass, play an Island, or cast either Gravecrawler.
            THEM.deciding(DecisionKind::Priority, 4),
        ]),
    // Player 0 owns the creature that player 1 controls, so the ban is on player 0.
    START
        .titled("Reflector Mage stops its own controller who owns the returned creature")
        .interaction(&[STEAL])
        .at(2, P1, LAST)
        .battlefield(P0, &[BEARS, PLAINS, ISLAND, ISLAND, FOREST, FOREST])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, FOREST, FOREST])
        .hand(P1, &[STEAL, BEARS])
        .actions(&[
            THEM.casts(STEAL),
            Resolve,
            THEM.controls(BEARS, 1),
            advance_to(3, LAST),
            ME.casts(MAGE),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            // P0 may pass or play an Island.
            ME.deciding(DecisionKind::Priority, 2),
            advance_to(4, LAST),
            THEM.casts(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
            advance_to(5, LAST),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
];

/// The names are those the creature had on the battlefield, which its card may not have in the
/// hand. A creature with no name, and one that left before the ability resolved, stop nothing.
pub const NAMES: &[Scenario] = &[
    // Player 1 copies player 0's creature while Threaten lasts, so the token is then the only
    // creature player 1 controls.
    START
        .titled("Reflector Mage returning a token copy stops the name it copied")
        .interaction(&[THREATEN, COUNTERPART])
        .at(2, P1, LAST)
        .battlefield(P0, &[BEARS, PLAINS, ISLAND, ISLAND])
        .battlefield(
            P1,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND, ISLAND, ISLAND, FOREST, FOREST,
            ],
        )
        .hand(P1, &[THREATEN, COUNTERPART, BEARS])
        .actions(&[
            THEM.casts(THREATEN),
            Resolve,
            THEM.casts(COUNTERPART),
            Resolve,
            THEM.controls(BEARS, 2),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, LAST),
            THEM.controls(BEARS, 1),
            ME.casts(MAGE),
            Resolve,
            Resolve,
            THEM.controls(BEARS, 0),
            THEM.has(Zone::Hand, BEARS, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(4, LAST),
            THEM.deciding(DecisionKind::Priority, 2),
        ]),
    START
        .titled("Reflector Mage returning a Clone stops the name it copied and not Clone")
        .interaction(&[CLONE])
        .at(2, P1, LAST)
        .battlefield(P0, &[BEARS, PLAINS, ISLAND, ISLAND])
        .battlefield(P1, &[ISLAND, ISLAND, FOREST, FOREST])
        .hand(P1, &[CLONE, BEARS])
        .actions(&[
            THEM.casts(CLONE),
            Resolve,
            THEM.picks_up_to(BEARS),
            THEM.controls(BEARS, 1),
            advance_to(3, LAST),
            ME.casts(MAGE),
            Resolve,
            Resolve,
            THEM.has(Zone::Hand, CLONE, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(4, LAST),
            // Pass, play an Island, or cast Clone.
            THEM.deciding(DecisionKind::Priority, 3),
        ]),
    START
        .titled("Reflector Mage returning a transformed creature leaves its front face castable")
        .interaction(&[DELVER])
        .permanents(
            P1,
            &[Permanent::new(DELVER).transformed(), Permanent::new(ISLAND)],
        )
        .actions(&[
            ME.casts(MAGE),
            Resolve,
            Resolve,
            THEM.has(Zone::Hand, DELVER, 1),
            advance_to(2, LAST),
            THEM.casts(DELVER),
            Resolve,
            THEM.controls(DELVER, 1),
        ]),
    START
        .titled("Reflector Mage returning a face-down creature stops no name")
        .interaction(&[MORPH])
        .at(2, P1, LAST)
        .battlefield(P1, &[MOUNTAIN; 4])
        .hand(P1, &[MORPH])
        .actions(&[
            THEM.casts_face(MORPH, FaceIx::DOWN),
            Resolve,
            THEM.face_down(MORPH, 1),
            advance_to(3, LAST),
            ME.casts(MAGE),
            Resolve,
            Resolve,
            THEM.has(Zone::Hand, MORPH, 1),
            advance_to(4, LAST),
            // Pass, play an Island, or cast the card face up or face down.
            THEM.deciding(DecisionKind::Priority, 4),
            THEM.casts(MORPH),
            Resolve,
            THEM.controls(MORPH, 1),
        ]),
    START
        .titled("Reflector Mage stops nothing when its target left first")
        .interaction(&[UNSUMMON])
        .battlefield(P1, &[BEARS, ISLAND, FOREST, FOREST])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            ME.casts(MAGE),
            Resolve,
            ME.passes(),
            THEM.casts(UNSUMMON),
            THEM.targets(BEARS),
            Resolve,
            THEM.has(Zone::Hand, BEARS, 1),
            advance_to(2, LAST),
            THEM.casts(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
        ]),
];

/// Player 1 controls a creature that player 2 owns. Player 1 may still cast that name, and player 2
/// may not until player 0's next turn.
pub const OF_THREE: &[Scenario] = &[POD
    .titled("Reflector Mage stops the owner and not the opponent who controlled the creature")
    .interaction(&[
        STEAL,
        names::ADELINE_RESPLENDENT_CATHAR,
        names::URZA_LORD_HIGH_ARTIFICER,
        names::REKI_THE_HISTORY_OF_KAMIGAWA,
    ])
    .at(2, P1, LAST)
    .battlefield(P0, MANA)
    .hand(P0, &[MAGE])
    .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, FOREST, FOREST])
    .hand(P1, &[STEAL, BEARS])
    .battlefield(P2, &[BEARS, FOREST, FOREST])
    .library(P0, &[ISLAND; 4])
    .library(P1, &[ISLAND; 4])
    .library(P2, &[ISLAND; 4])
    .actions(&[
        THEM.casts(STEAL),
        Resolve,
        THEM.controls(BEARS, 1),
        advance_to(4, LAST),
        ME.casts(MAGE),
        Resolve,
        Resolve,
        Player(P2).has(Zone::Hand, BEARS, 1),
        advance_to(5, LAST),
        THEM.casts(BEARS),
        Resolve,
        THEM.controls(BEARS, 1),
        advance_to(6, LAST),
        // P2 may pass or play an Island.
        Player(P2).deciding(DecisionKind::Priority, 2),
        advance_to(7, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.done_attacking(),
        advance_to(8, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.done_attacking(),
        advance_to(9, LAST),
        Player(P2).casts(BEARS),
        Resolve,
        Player(P2).controls(BEARS, 1),
    ])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(MAGE, STOPPED), (MAGE, NAMES), (MAGE, OF_THREE)];
