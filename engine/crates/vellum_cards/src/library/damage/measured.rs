//! Damage equal to a creature's toughness
//! ([`vellum_card::Trigger::deals_damage_equal_to_toughness`]), and an amount added for the rest
//! of the turn to the noncombat damage of a player's sources
//! ([`vellum_card::Effect::ReplaceDamage`] with [`vellum_card::Rewrite::PlusAmount`]).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

pub const TAII: &str = names::TAII_WAKEEN_PERFECT_SHOT;
const BEARS: &str = names::GRIZZLY_BEARS;
const SHOCK: &str = names::SHOCK;
const BOLT: &str = names::LIGHTNING_BOLT;
const FANATIC: &str = names::MOGG_FANATIC;
const MOUNTAIN: &str = names::MOUNTAIN;
const LIBRARY: [&str; 3] = [names::ISLAND; 3];

/// What is compared is the damage dealt, not the damage left to deal, and
/// not lethal damage. A source that was sacrificed to deal its damage is still "a source you
/// control", and an added amount counts.
pub const EQUAL_TO_TOUGHNESS: &[Scenario] = &[
    Scenario::new("Taii Wakeen draws for 2 damage to a creature with toughness 2")
        .interaction(&[SHOCK])
        .battlefield(P0, &[TAII, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[SHOCK])
        .library(P0, &LIBRARY)
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Taii Wakeen draws nothing for 3 damage to a creature with toughness 2")
        .interaction(&[BOLT])
        .battlefield(P0, &[TAII, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[BOLT])
        .library(P0, &LIBRARY)
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Taii Wakeen ignores the damage already marked on a creature")
        .interaction(&[SHOCK, FANATIC, names::HILL_GIANT])
        .battlefield(P0, &[TAII, FANATIC, MOUNTAIN])
        .battlefield(P1, &[names::HILL_GIANT])
        .hand(P0, &[SHOCK])
        .library(P0, &LIBRARY)
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(names::HILL_GIANT),
            Resolve,
            ME.activates(FANATIC, 0),
            ME.targets(names::HILL_GIANT),
            Resolve,
            THEM.has(Zone::Graveyard, names::HILL_GIANT, 1),
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Taii Wakeen draws for the damage of a creature sacrificed to deal it")
        .interaction(&[FANATIC, names::LLANOWAR_ELVES])
        .battlefield(P0, &[TAII, FANATIC])
        .battlefield(P1, &[names::LLANOWAR_ELVES])
        .library(P0, &LIBRARY)
        .actions(&[
            ME.activates(FANATIC, 0),
            ME.targets(names::LLANOWAR_ELVES),
            Resolve,
            THEM.has(Zone::Graveyard, names::LLANOWAR_ELVES, 1),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Taii Wakeen draws nothing for an opponent's damage")
        .interaction(&[SHOCK])
        .battlefield(P0, &[TAII, BEARS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SHOCK])
        .library(P0, &LIBRARY)
        .actions(&[
            ME.passes(),
            THEM.casts(SHOCK),
            THEM.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            stack(0),
        ]),
];

/// "The value of that variable is determined only once, on resolution" ([CR 611.2d]), and the
/// effect lasts for the turn, for noncombat damage alone.
///
/// [CR 611.2d]: https://yawgatog.com/resources/magic-rules/#R6112d
pub const PLUS_X_THIS_TURN: &[Scenario] = &[
    Scenario::new("Taii Wakeen adds X to the damage of each source this turn")
        .interaction(&[SHOCK])
        .battlefield(
            P0,
            &[
                TAII, BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[SHOCK, SHOCK, SHOCK])
        .library(P0, &LIBRARY)
        .library(P1, &LIBRARY)
        .actions(&[
            ME.activates(TAII, 1),
            ME.answers(DecisionKind::X, Pick::Number { n: 2 }),
            Resolve,
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(12),
        ]),
    Scenario::new("Taii Wakeen draws when the added damage makes it equal the toughness")
        .interaction(&[FANATIC])
        .battlefield(P0, &[TAII, FANATIC, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .library(P0, &LIBRARY)
        .actions(&[
            ME.activates(TAII, 1),
            ME.answers(DecisionKind::X, Pick::Number { n: 1 }),
            Resolve,
            ME.activates(FANATIC, 0),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
];
