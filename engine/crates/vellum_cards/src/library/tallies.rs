//! Turn tallies: "if you descended this turn" ([CR 700.11]): "'The number of times [a player]
//! descended this turn' means 'the number of permanent cards put into [that player's]
//! graveyard from anywhere this turn.'" Enterprising Scallywag makes a Treasure at its
//! controller's end step if they did. Void asks two more, of every player: "if a nonland
//! permanent left the battlefield this turn or a spell was warped this turn". Insatiable
//! Skittermaw gets a +1/+1 counter at its controller's end step if either happened.
//!
//! [CR 700.11]: https://yawgatog.com/resources/magic-rules/#R70011

use vellum_card::{Castings, CounterKind, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props, tokens};

/// A 2/2 that makes a Treasure at its controller's end step if they descended this turn.
pub const SCALLYWAG: &str = names::ENTERPRISING_SCALLYWAG;
/// A creature card: a permanent card, which descends as it is put into a graveyard.
const SAMBAR: &str = props::VANILLA.card;
/// Counterspell: an instant, to counter a creature spell with, and itself not a permanent
/// card.
const COUNTER: &str = props::INSTANT.card;
/// Hired Blade: a creature card with flash, for the opponent to cast on their opponent's turn.
const BLADE: &str = props::FLASH_CREATURE.card;

/// A creature spell the opponent counters puts a creature card, a permanent card, into its
/// owner's graveyard from the stack, so its owner descended and Enterprising Scallywag makes a
/// Treasure at their end step. Countering the opponent's creature spell makes no Treasure: the
/// opponent descended, not Scallywag's controller, and Counterspell, which went to the
/// controller's graveyard, is not a permanent card. Scallywag stays home from combat in both.
pub const DESCENDED: &[Scenario] = &[
    Scenario::new("A creature card countered on the stack descends and makes a Treasure")
        .battlefield(P0, &[SCALLYWAG, names::ISLAND, names::ISLAND])
        .hand(P0, &[SAMBAR])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(SAMBAR),
            THEM.casts(COUNTER),
            ME.has(Zone::Graveyard, SAMBAR, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.controls(tokens::TREASURE_TOKEN, 1),
        ]),
    Scenario::new("The opponent descending and your instant card make no Treasure")
        .battlefield(P0, &[SCALLYWAG, names::ISLAND, names::ISLAND])
        .hand(P0, &[COUNTER])
        .battlefield(P1, &[names::SWAMP, names::ISLAND, names::ISLAND])
        .hand(P1, &[BLADE])
        .actions(&[
            THEM.casts(BLADE),
            ME.casts(COUNTER),
            Resolve,
            THEM.has(Zone::Graveyard, BLADE, 1),
            ME.has(Zone::Graveyard, COUNTER, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.controls(tokens::TREASURE_TOKEN, 0),
        ]),
];

/// A 2/2 that gets a +1/+1 counter at its controller's end step if void is on.
const SKITTERMAW: &str = names::INSATIABLE_SKITTERMAW;
/// A 3/3 with haste and warp {1}{R}.
const MECHAN: &str = names::RED_TIGER_MECHAN;
/// "Exile target creature. Its controller gains life equal to its power."
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const BEARS: &str = names::GRIZZLY_BEARS;
/// Player 0 casts Red Tiger Mechan for its warp cost.
const WARPS_MECHAN: Action = Action::Cast {
    player: P0,
    card: MECHAN,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// Void ([`vellum_card::Condition::VOID`]) asks whether a nonland permanent left the
/// battlefield this turn, whoever controlled it, or a spell was warped this turn
/// ([CR 702.185c]): "This means that a spell was cast for its warp cost this turn." A token is
/// a nonland permanent and a land that is a creature too is a land. A countered spell was still
/// warped, and a warped card cast from exile for its mana cost is not. The next turn begins with
/// void off. The ability triggers only if void is on as the end step begins ([CR 603.4]).
///
/// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
/// [CR 702.185c]: https://yawgatog.com/resources/magic-rules/#R702185c
pub const VOID: &[Scenario] = &[
    Scenario::new("A land that left does not turn void on")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[names::STONE_RAIN])
        .battlefield(
            P0,
            &[
                SKITTERMAW,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[names::STONE_RAIN])
        .battlefield(P1, &[names::FOREST])
        .actions(&[
            ME.casts(names::STONE_RAIN),
            ME.targets(names::FOREST),
            Resolve,
            THEM.has(Zone::Graveyard, names::FOREST, 1),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.counters(SKITTERMAW, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("A token that left turns void on")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[names::RAISE_THE_ALARM, SWORDS])
        .battlefield(
            P0,
            &[SKITTERMAW, names::PLAINS, names::PLAINS, names::PLAINS],
        )
        .hand(P0, &[names::RAISE_THE_ALARM, SWORDS])
        .actions(&[
            ME.casts(names::RAISE_THE_ALARM),
            Resolve,
            ME.casts(SWORDS),
            ME.targets("Soldier Token"),
            Resolve,
            ME.controls("Soldier Token", 1),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.counters(SKITTERMAW, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("An opponent's permanent that left turns void on for one turn")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[SWORDS, BEARS])
        .battlefield(P0, &[SKITTERMAW, names::PLAINS])
        .hand(P0, &[SWORDS])
        .battlefield(P1, &[BEARS])
        .library(P0, &[names::ISLAND; 3])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(SWORDS),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.counters(SKITTERMAW, CounterKind::PlusOne, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            stack(0),
            ME.counters(SKITTERMAW, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("A warped spell that was countered turns void on")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[MECHAN])
        .battlefield(P0, &[SKITTERMAW, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[MECHAN])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            WARPS_MECHAN,
            THEM.casts(COUNTER),
            ME.has(Zone::Graveyard, MECHAN, 1),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.counters(SKITTERMAW, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("A warped card cast from exile for its mana cost was not warped")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[MECHAN])
        .battlefield(
            P0,
            &[
                SKITTERMAW,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[MECHAN])
        .library(P0, &[names::SWAMP, names::ISLAND])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            WARPS_MECHAN,
            Resolve,
            ME.passes(),
            ME.chooses(DecisionKind::TriggerOrder, SKITTERMAW),
            stack(2),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, MECHAN, 1),
            ME.counters(SKITTERMAW, CounterKind::PlusOne, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(MECHAN),
            Resolve,
            ME.controls(MECHAN, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            stack(0),
            ME.counters(SKITTERMAW, CounterKind::PlusOne, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::ENTERPRISING_SCALLYWAG, DESCENDED),
    (SKITTERMAW, VOID),
];
