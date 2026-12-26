//! Damage prevented in part ([CR 615.10]), a player kept from every ability but mana abilities and
//! loyalty abilities ([CR 602.5], [CR 606.2]), and counters of every kind kept from players and
//! from some permanents ([CR 122.1], [CR 122.6]).
//!
//! [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
//! [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
//! [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
//! [CR 606.2]: https://yawgatog.com/resources/magic-rules/#R6062
//! [CR 615.10]: https://yawgatog.com/resources/magic-rules/#R61510

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const DJERU: &str = names::DJERU_WITH_EYES_OPEN;
const SPLENDOR: &str = names::OVERWHELMING_SPLENDOR;
const SOLEMNITY: &str = names::SOLEMNITY;

const WALKER: &str = props::PLANESWALKER.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
const SHOCK: &str = names::SHOCK;
const BEAST: &str = names::QUESTING_BEAST;
const STONE: &str = names::MIND_STONE;
const INFECTED: &str = names::GLISTENER_ELF;
const BALLISTA: &str = names::WALKING_BALLISTA;
const SAGA: &str = names::THE_ELDEST_REBORN;
const SPARK: &str = names::THE_AETHERSPARK;
const DRUID: &str = names::DEVOTED_DRUID;
const SNAKE: &str = names::SNAKE_OF_THE_GOLDEN_GROVE;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const PLAINS: &str = names::PLAINS;

/// "If a source would deal damage to a planeswalker you control, prevent 1 of that damage."
const ONE_LESS: &[Scenario] = &[
    Scenario::new("A spell deals 1 less damage to your planeswalker")
        .interaction(&[SHOCK])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[DJERU, WALKER])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SHOCK])
        .actions(&[
            THEM.casts(SHOCK),
            THEM.targets(WALKER),
            Resolve,
            ME.has_loyalty(WALKER, 2),
        ]),
    Scenario::new("Damage to you and to an opponent's planeswalker is not prevented")
        .interaction(&[SHOCK])
        .battlefield(P0, &[DJERU, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[WALKER])
        .hand(P0, &[SHOCK, SHOCK])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(WALKER),
            Resolve,
            THEM.has_loyalty(WALKER, 1),
            ME.casts(SHOCK),
            ME.targets_player(ME),
            Resolve,
            ME.life(18),
        ]),
    Scenario::new("Combat damage that can't be prevented is dealt in full")
        .interaction(&[BEAST])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[DJERU])
        .permanents(
            P0,
            &[Permanent::new(WALKER).counters(CounterKind::Loyalty, 6)],
        )
        .battlefield(P1, &[BEAST])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEAST),
            THEM.chooses(DecisionKind::AttackTarget, WALKER),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::PostcombatMain),
            ME.has_loyalty(WALKER, 2),
        ]),
];

/// "Enchanted player can't activate abilities that aren't mana abilities or loyalty abilities."
const MANA_AND_LOYALTY: &[Scenario] = &[
    Scenario::new("The enchanted player activates mana abilities and loyalty abilities alone")
        .interaction(&[STONE])
        .battlefield(P0, &[PLAINS; 8])
        .battlefield(P1, &[STONE, SAMBAR, WALKER, FOREST])
        .hand(P0, &[SPLENDOR])
        .hand(P1, &[BEARS])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(SPLENDOR),
            ME.targets_player(THEM),
            Resolve,
            THEM.pt(SAMBAR, 1, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.can_activate(STONE, false),
            THEM.can_activate(WALKER, true),
            // Mind Stone's mana ability helps to pay.
            THEM.casts(BEARS),
            THEM.tapped(STONE, 1),
            Resolve,
            THEM.pt(BEARS, 1, 1),
        ]),
    Scenario::new("The other player's abilities and creatures are as they were")
        .interaction(&[STONE])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, STONE,
                BEARS,
            ],
        )
        .hand(P0, &[SPLENDOR])
        .actions(&[
            ME.casts(SPLENDOR),
            ME.targets_player(THEM),
            Resolve,
            ME.pt(BEARS, 2, 2),
            ME.can_activate(STONE, true),
        ]),
];

/// "Players can't get counters. Counters can't be put on artifacts, creatures, enchantments, or
/// lands."
const NO_COUNTERS: &[Scenario] = &[
    Scenario::new("Damage from a source with infect gives no counter and costs no life")
        .interaction(&[INFECTED])
        .battlefield(P0, &[SOLEMNITY, INFECTED])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(INFECTED),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.player_counters(CounterKind::Poison, 0),
            THEM.life(20),
        ]),
    Scenario::new("A creature enters without its counters")
        .interaction(&[BALLISTA])
        .battlefield(P0, &[SOLEMNITY, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[BALLISTA])
        .actions(&[
            ME.casts(BALLISTA),
            ME.x(2),
            Resolve,
            ME.has(Zone::Graveyard, BALLISTA, 1),
        ]),
    Scenario::new("A planeswalker enters with its loyalty and adds to it")
        .battlefield(P0, &[SOLEMNITY, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[WALKER])
        .actions(&[
            ME.casts(WALKER),
            Resolve,
            ME.has_loyalty(WALKER, 3),
            ME.activates(WALKER, 0),
            ME.targets_player(THEM),
            ME.has_loyalty(WALKER, 5),
        ]),
    Scenario::new("A Saga never gets a lore counter")
        .interaction(&[SAGA])
        .battlefield(P0, &[SOLEMNITY, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[SAMBAR])
        .hand(P0, &[SAGA])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(SAGA),
            Resolve,
            ME.counters(SAGA, CounterKind::Lore, 0),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.answers(DecisionKind::Attacker, Pick::Done),
            advance_to(3, TurnStep::PrecombatMain),
            ME.counters(SAGA, CounterKind::Lore, 0),
            THEM.controls(SAMBAR, 1),
        ]),
    // The planeswalker has its loyalty before Solemnity, which removes none.
    Scenario::new("An artifact planeswalker can't pay to add loyalty")
        .interaction(&[SPARK])
        .battlefield(P0, &[SAMBAR, PLAINS, PLAINS, PLAINS, FOREST, FOREST])
        .permanents(
            P0,
            &[Permanent::new(SPARK).counters(CounterKind::Loyalty, 4)],
        )
        .hand(P0, &[SOLEMNITY, BEARS])
        .actions(&[
            ME.can_activate(SPARK, true),
            ME.casts(SOLEMNITY),
            Resolve,
            ME.has_loyalty(SPARK, 4),
            ME.can_activate(SPARK, false),
        ]),
    Scenario::new("An ability that costs a counter can't be activated")
        .interaction(&[DRUID])
        .battlefield(P0, &[SOLEMNITY, FOREST, FOREST])
        .permanents(P0, &[Permanent::new(DRUID).tapped()])
        .hand(P0, &[BEARS])
        .actions(&[ME.can_activate(DRUID, false)]),
    Scenario::new("An opponent can't pay tribute")
        .interaction(&[SNAKE])
        .battlefield(P0, &[SOLEMNITY, FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[SNAKE])
        .actions(&[
            ME.casts(SNAKE),
            Resolve,
            Resolve,
            ME.pt(SNAKE, 4, 4),
            ME.life(24),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DJERU, ONE_LESS),
    (SPLENDOR, MANA_AND_LOYALTY),
    (SOLEMNITY, NO_COUNTERS),
];
