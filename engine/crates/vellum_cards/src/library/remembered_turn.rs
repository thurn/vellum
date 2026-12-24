//! What a card asks about earlier in the turn after the thing it asks about has gone: a
//! permanent that entered, cards that left a graveyard, a Food that was sacrificed, and whether
//! a spell was the first of its kind ([CR 608.2i]): "Some effects look back in time and require
//! information about previous game states and actions rather than considering the current game
//! state."
//!
//! [CR 608.2i]: https://yawgatog.com/resources/magic-rules/#R6082i

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, advance_to, stack};

use crate::{names, props, tokens};

const VILLAGE: &str = names::LILYPAD_VILLAGE;
const WARDEN: &str = names::WATERSPOUT_WARDEN;
const OVERSEER: &str = names::BONECACHE_OVERSEER;
const ALANIA: &str = names::ALANIA_DIVERGENT_STORM;
const SAVOR: &str = names::SAVOR;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = props::GREEN_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const WHEEL: &str = props::UNTARGETED_SPELL.card;

/// Attack with the Warden in the first turn, up to its trigger.
const ATTACKS: [Action; 4] = [
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(WARDEN),
    advance_to(1, TurnStep::DeclareAttackers),
];

/// "Activate only if a Bird, Frog, Otter, or Rat entered the battlefield under your control
/// this turn": one that has died since counts, and another creature does not.
const ENTERED: &[Scenario] = &[
    Scenario::new("Lilypad Village surveils after a Frog that entered has died")
        .interaction(&[WARDEN, BOLT])
        .battlefield(P0, &[names::ISLAND; 4])
        .hand(P0, &[WARDEN, VILLAGE])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(WARDEN),
            Resolve,
            ME.plays(VILLAGE),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(WARDEN),
            Resolve,
            ME.controls(WARDEN, 0),
            ME.can_activate(VILLAGE, true),
        ]),
    Scenario::new("A Thopter entering does not let Lilypad Village surveil")
        .interaction(&[BOLT])
        .battlefield(P0, &[names::ISLAND, names::MOUNTAIN])
        .hand(P0, &[THOPTER, VILLAGE, BOLT])
        .actions(&[
            ME.casts(THOPTER),
            Resolve,
            ME.plays(VILLAGE),
            // The Bolt in hand keeps the player's priority, which the question needs.
            ME.can_activate(VILLAGE, false),
        ]),
];

/// "If another creature entered the battlefield under your control this turn".
const ANOTHER: &[Scenario] = &[
    Scenario::new("Waterspout Warden flies over a blocker after a creature entered")
        .battlefield(P0, &[WARDEN])
        .hand(P0, &[THOPTER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(THOPTER),
            Resolve,
            ATTACKS[0],
            ATTACKS[1],
            ATTACKS[2],
            ATTACKS[3],
            stack(1),
            Resolve,
            advance_to(1, TurnStep::End),
            THEM.life(17),
        ]),
    Scenario::new("Waterspout Warden does not trigger when nothing else entered")
        .battlefield(P0, &[WARDEN])
        .actions(&[ATTACKS[0], ATTACKS[1], ATTACKS[2], ATTACKS[3], stack(0)]),
];

/// "Three or more cards left your graveyard this turn or if you've sacrificed a Food".
const FED: &[Scenario] = &[
    Scenario::new("Three cards shuffled out of the graveyard let Bonecache Overseer draw")
        .battlefield(P0, &[OVERSEER, names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P0, &[WHEEL])
        .graveyard(P0, &[names::FOREST; 3])
        .library(P0, &[names::SWAMP; 10])
        .library(P1, &[names::MOUNTAIN; 10])
        .actions(&[
            ME.can_activate(OVERSEER, false),
            ME.casts(WHEEL),
            Resolve,
            ME.activates(OVERSEER, 0),
            Resolve,
            ME.life(19),
            ME.has_cards(Zone::Hand, 8),
        ]),
    Scenario::new("Two cards leaving the graveyard are not enough for Bonecache Overseer")
        .battlefield(P0, &[OVERSEER, names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P0, &[WHEEL])
        .graveyard(P0, &[names::FOREST; 2])
        .library(P0, &[names::SWAMP; 10])
        .library(P1, &[names::MOUNTAIN; 10])
        .actions(&[ME.casts(WHEEL), Resolve, ME.can_activate(OVERSEER, false)]),
    Scenario::new("A Food eaten earlier in the turn lets Bonecache Overseer draw")
        .interaction(&[SAVOR])
        .battlefield(
            P0,
            &[
                OVERSEER,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P0, &[SAVOR])
        .library(P0, &[names::SWAMP; 2])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(SAVOR),
            ME.targets(BEARS),
            Resolve,
            ME.can_activate(OVERSEER, false),
            ME.activates(tokens::FOOD_TOKEN, 0),
            Resolve,
            ME.life(23),
            ME.activates(OVERSEER, 0),
            Resolve,
            ME.life(22),
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// "If it's the first instant spell ... you've cast this turn": the first one is copied for a
/// card the opponent draws, and the second does not trigger.
const FIRST: &[Scenario] = &[
    Scenario::new("Alania copies the first instant of the turn and not the second")
        .interaction(&[BOLT])
        .battlefield(P0, &[ALANIA, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[BOLT, BOLT])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.yes(),
            ME.targets_player(THEM),
            THEM.has_cards(Zone::Hand, 1),
            Resolve,
            Resolve,
            THEM.life(14),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(11),
        ]),
    // CR 608.2h: a spell that has left the stack is copied as it last was there.
    Scenario::new("Alania copies a spell that was countered before its trigger resolved")
        .interaction(&[BOLT])
        .battlefield(P0, &[ALANIA, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[names::COUNTERSPELL])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            THEM.casts(names::COUNTERSPELL),
            ME.yes(),
            ME.has(Zone::Graveyard, BOLT, 1),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("Declining Alania's draw copies nothing")
        .interaction(&[BOLT])
        .battlefield(P0, &[ALANIA, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.no(),
            stack(1),
            THEM.has_cards(Zone::Hand, 0),
            Resolve,
            THEM.life(17),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (VILLAGE, ENTERED),
    (WARDEN, ANOTHER),
    (OVERSEER, FED),
    (ALANIA, FIRST),
];
