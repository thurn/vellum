//! Turn tallies: "if you descended this turn" ([CR 700.11]): "'The number of times [a player]
//! descended this turn' means 'the number of permanent cards put into [that player's]
//! graveyard from anywhere this turn.'" Enterprising Scallywag makes a Treasure at its
//! controller's end step if they did.
//!
//! [CR 700.11]: https://yawgatog.com/resources/magic-rules/#R70011

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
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

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(names::ENTERPRISING_SCALLYWAG, DESCENDED)];
