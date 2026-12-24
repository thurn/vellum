//! A planeswalker that can't be attacked
//! ([CR 508.1c](https://yawgatog.com/resources/magic-rules/#R5081c)).

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const SPARK: &str = names::THE_AETHERSPARK;
const BEARS: &str = props::GREEN_CREATURE.card;
const SPIRIT: &str = props::FLIER.card;

/// The restriction holds only while the Equipment is attached to a creature, as the ability's
/// condition says, and an attacker then has one thing to attack: the player. The granted trigger
/// counts the damage of its controller's turn and not of another's.
const ATTACKS: &[Scenario] = &[
    Scenario::new("A planeswalker attached to a creature can't be attacked")
        .permanents(P0, &[Permanent::new(SPARK), Permanent::new(BEARS).sick()])
        .battlefield(P1, &[SPIRIT])
        .actions(&[
            ME.activates(SPARK, 2),
            ME.target_count(1),
            Resolve,
            ME.has_loyalty(SPARK, 5),
            ME.counters(BEARS, CounterKind::PlusOne, 1),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // There is no question of what the creature attacks.
            THEM.attacks_with(SPIRIT),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(17),
            ME.has_loyalty(SPARK, 5),
        ]),
    Scenario::new("The same planeswalker attached to nothing can be attacked")
        .permanents(P0, &[Permanent::new(SPARK), Permanent::new(BEARS).sick()])
        .battlefield(P1, &[SPIRIT])
        .actions(&[
            ME.activates(SPARK, 2),
            ME.target_count(0),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(SPIRIT),
            THEM.chooses(DecisionKind::AttackTarget, SPARK),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            ME.has_loyalty(SPARK, 2),
        ]),
    Scenario::new("Combat damage of the equipped creature puts that many loyalty counters")
        .battlefield(P0, &[SPARK, BEARS])
        .actions(&[
            ME.activates(SPARK, 2),
            ME.target_count(1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            THEM.life(17),
            ME.has_loyalty(SPARK, 8),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(SPARK, ATTACKS)];
