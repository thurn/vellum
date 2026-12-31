//! What a card asks about earlier in the turn after the thing it asks about has gone: a
//! permanent that entered, the counters a player put on their creatures, cards that left a graveyard, a Food that was sacrificed, and whether
//! a spell was the first of its kind ([CR 608.2i]): "Some effects look back in time and require
//! information about previous game states and actions rather than considering the current game
//! state."
//!
//! [CR 608.2i]: https://yawgatog.com/resources/magic-rules/#R6082i

use vellum_engine::state::CounterKind::PlusOne;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, advance_to, stack};

use crate::{names, props, tokens};

const VILLAGE: &str = names::LILYPAD_VILLAGE;
const WARDEN: &str = names::WATERSPOUT_WARDEN;
const TRAPFINDER: &str = names::NIMBLE_TRAPFINDER;
const HORNBEETLE: &str = names::IRIDESCENT_HORNBEETLE;
const INSECT: &str = tokens::INSECT_TOKEN;
const GROWTH: &str = names::BATTLEGROWTH;
/// A Human Wizard.
const APPRENTICE: &str = names::DARING_APPRENTICE;
/// A Merfolk Rogue.
const LOOTER: &str = names::MERFOLK_LOOTER;
/// A Goblin Warrior.
const ELITE: &str = names::GOBLIN_ELITE_INFANTRY;
/// A Human Cleric.
const ATTENDANT: &str = names::SOULS_ATTENDANT;
const FERVOR: &str = names::FERVOR;
const COPTER: &str = names::SMUGGLERS_COPTER;
const PROGRESS: &str = names::STEADY_PROGRESS;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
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

/// "If you had another Cleric, Rogue, Warrior, or Wizard enter the battlefield under your control
/// this turn", and the full party's trigger.
const TRAPFINDERS: &[Scenario] = &[
    Scenario::new("Nimble Trapfinder can be blocked when it alone entered")
        .interaction(&[FERVOR])
        .battlefield(P0, &[FERVOR, ISLAND, ISLAND])
        .hand(P0, &[TRAPFINDER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(TRAPFINDER),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TRAPFINDER),
            Action::choose(P1, DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
    Scenario::new("Nimble Trapfinder can't be blocked after a second Rogue entered")
        .interaction(&[FERVOR, LOOTER])
        .battlefield(P0, &[FERVOR, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[TRAPFINDER, LOOTER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(TRAPFINDER),
            Resolve,
            ME.casts(LOOTER),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TRAPFINDER),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("Nimble Trapfinder can't be blocked after a Wizard that entered has died")
        .interaction(&[APPRENTICE, BOLT])
        .battlefield(P0, &[TRAPFINDER, ISLAND, ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[APPRENTICE, BOLT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(APPRENTICE),
            Resolve,
            ME.casts(BOLT),
            ME.targets(APPRENTICE),
            Resolve,
            ME.controls(APPRENTICE, 0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TRAPFINDER),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("A full party has each of Nimble Trapfinder's creatures draw a card")
        .interaction(&[APPRENTICE, ATTENDANT, ELITE])
        .battlefield(P0, &[TRAPFINDER, ATTENDANT, ELITE, APPRENTICE])
        .library(P0, &[FOREST, FOREST, FOREST])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            stack(1),
            Resolve,
            ME.passes(),
            ME.attacks_with(TRAPFINDER),
            ME.attacks_with(ELITE),
            ME.done_attacking(),
            ME.chooses(DecisionKind::TriggerOrder, TRAPFINDER),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
            ME.has_cards(Zone::Hand, 2),
        ]),
    Scenario::new("Three party roles are not a full party for Nimble Trapfinder")
        .interaction(&[APPRENTICE, ELITE, LOOTER])
        .battlefield(P0, &[TRAPFINDER, LOOTER, ELITE, APPRENTICE])
        .actions(&[advance_to(1, TurnStep::BeginningOfCombat), stack(0)]),
];

/// "For each +1/+1 counter you've put on creatures under your control this turn".
const COUNTED: &[Scenario] = &[
    // The opponent who pays tribute puts its counters (CR 702.104a).
    Scenario::new("Iridescent Hornbeetle makes no Insect for tribute an opponent paid")
        .interaction(&[names::SNAKE_OF_THE_GOLDEN_GROVE])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[HORNBEETLE, FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[names::SNAKE_OF_THE_GOLDEN_GROVE])
        .actions(&[
            ME.casts(names::SNAKE_OF_THE_GOLDEN_GROVE),
            Resolve,
            THEM.yes(),
            ME.counters(names::SNAKE_OF_THE_GOLDEN_GROVE, PlusOne, 3),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(INSECT, 0),
        ]),
    Scenario::new("Iridescent Hornbeetle counts counters and not the times they were put")
        .interaction(&[GROWTH, names::ARCBOUND_WORKER, names::HARDENED_SCALES])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(
            P0,
            &[HORNBEETLE, names::HARDENED_SCALES, FOREST, FOREST, FOREST],
        )
        .hand(P0, &[GROWTH, names::ARCBOUND_WORKER])
        .actions(&[
            // Two counters on the Hornbeetle, and two that the Worker enters with.
            ME.casts(GROWTH),
            Resolve,
            ME.casts(names::ARCBOUND_WORKER),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(INSECT, 4),
        ]),
    Scenario::new("Iridescent Hornbeetle counts the counter of a creature that has died")
        .interaction(&[BOLT, GROWTH])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[HORNBEETLE, BEARS, FOREST, MOUNTAIN])
        .hand(P0, &[GROWTH, BOLT])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(BEARS),
            Resolve,
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 0),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(INSECT, 1),
        ]),
    Scenario::new("Iridescent Hornbeetle counts no counter across the table either way")
        .interaction(&[GROWTH])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[HORNBEETLE, FOREST])
        .hand(P0, &[GROWTH])
        .battlefield(P1, &[BEARS, FOREST])
        .hand(P1, &[GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(BEARS),
            THEM.casts(GROWTH),
            THEM.targets(HORNBEETLE),
            Resolve,
            ME.counters(HORNBEETLE, PlusOne, 1),
            THEM.counters(BEARS, PlusOne, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(INSECT, 0),
        ]),
    Scenario::new("Iridescent Hornbeetle does not count a counter put on a noncreature")
        .interaction(&[COPTER, PROGRESS])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[HORNBEETLE, ISLAND, ISLAND, ISLAND])
        .permanents(
            P0,
            &[
                Permanent::new(BEARS).counters(PlusOne, 1),
                Permanent::new(COPTER).counters(PlusOne, 1),
            ],
        )
        .hand(P0, &[PROGRESS])
        .library(P0, &[FOREST, FOREST])
        .actions(&[
            ME.casts(PROGRESS),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(COPTER),
            ME.counters(COPTER, PlusOne, 2),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(INSECT, 1),
        ]),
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
    (TRAPFINDER, TRAPFINDERS),
    (HORNBEETLE, COUNTED),
    (OVERSEER, FED),
    (ALANIA, FIRST),
];
