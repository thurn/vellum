//! Every counter taken from a creature or a player, who can then have no new one for as long as
//! the permanent that said so remains on the battlefield ([CR 122.1], [CR 611.2b]).
//!
//! [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
//! [CR 611.2b]: https://yawgatog.com/resources/magic-rules/#R6112b

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Counters, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const CLEANSER: &str = names::SUNCLEANSER;
const BEARS: &str = props::GREEN_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
const DREADMAW: &str = names::COLOSSAL_DREADMAW;
const AFFLICTION: &str = names::GRIM_AFFLICTION;
const UNSUMMON: &str = names::UNSUMMON;
const SHIFT: &str = names::CLOUDSHIFT;
const GROUNDS: &str = names::NESTING_GROUNDS;
const INFECTED: &str = names::GLISTENER_ELF;
const ATTUNE: &str = names::ATTUNE_WITH_AETHER;
const PROLOGUE: &str = names::PROLOGUE_TO_PHYRESIS;
const DRUID: &str = names::DEVOTED_DRUID;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;

const PLUS: CounterKind = CounterKind::PlusOne;
const MINUS: CounterKind = CounterKind::MinusOne;
const ENERGY: CounterKind = CounterKind::Energy;
const POISON: CounterKind = CounterKind::Poison;

/// The mode of the first "enters" ability on the stack: 0 for the creature, 1 for the opponent.
const fn mode(index: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: index })
}

const fn counters(kind: CounterKind, count: u8) -> Counters {
    Counters { kind, count }
}

/// "Remove all counters from target creature. It can't have counters put on it for as long as this
/// creature remains on the battlefield."
const OF_A_CREATURE: &[Scenario] = &[
    Scenario::new("Suncleanser takes every counter from a creature, which then gets none")
        .interaction(&[AFFLICTION, DREADMAW])
        .hand(P0, &[CLEANSER, AFFLICTION, AFFLICTION])
        .battlefield(
            P0,
            &[PLAINS, PLAINS, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP],
        )
        .permanents(
            P1,
            &[
                Permanent::new(BEARS)
                    .counters(PLUS, 2)
                    .counters(CounterKind::Charge, 1),
                Permanent::new(DREADMAW),
            ],
        )
        .actions(&[
            ME.casts(CLEANSER),
            Resolve,
            mode(0),
            ME.targets(BEARS),
            Resolve,
            THEM.counters(BEARS, PLUS, 0),
            THEM.counters(BEARS, CounterKind::Charge, 0),
            ME.casts(AFFLICTION),
            ME.targets(BEARS),
            Resolve,
            THEM.counters(BEARS, MINUS, 0),
            THEM.pt(BEARS, 2, 2),
            // Only the creature it targeted is kept from having counters.
            ME.casts(AFFLICTION),
            ME.targets(DREADMAW),
            Resolve,
            ME.picks_up_to(DREADMAW),
            THEM.counters(DREADMAW, MINUS, 2),
        ]),
    // Rulings of cards with the same duration, and CR 611.2b: a duration that never starts does
    // nothing. The counters are removed all the same.
    Scenario::new("Suncleanser returned to hand in response still takes the counters")
        .interaction(&[UNSUMMON, AFFLICTION, DREADMAW])
        .hand(P0, &[CLEANSER, UNSUMMON, AFFLICTION])
        .battlefield(P0, &[PLAINS, PLAINS, ISLAND, SWAMP, SWAMP, SWAMP])
        .permanents(P1, &[Permanent::new(DREADMAW).counters(PLUS, 1)])
        .actions(&[
            ME.casts(CLEANSER),
            Resolve,
            mode(0),
            ME.targets(DREADMAW),
            ME.casts(UNSUMMON),
            ME.targets(CLEANSER),
            Resolve,
            ME.has(Zone::Hand, CLEANSER, 1),
            Resolve,
            THEM.counters(DREADMAW, PLUS, 0),
            ME.casts(AFFLICTION),
            // It is the only creature left to target.
            Resolve,
            ME.done_picking(),
            THEM.counters(DREADMAW, MINUS, 1),
        ]),
    Scenario::new("The creature gets counters again once both Suncleansers have left")
        .interaction(&[UNSUMMON, AFFLICTION, DREADMAW])
        .hand(
            P0,
            &[
                CLEANSER, CLEANSER, AFFLICTION, AFFLICTION, UNSUMMON, UNSUMMON,
            ],
        )
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, ISLAND,
                ISLAND,
            ],
        )
        .permanents(P1, &[Permanent::new(DREADMAW).counters(PLUS, 1)])
        .actions(&[
            ME.casts(CLEANSER),
            Resolve,
            mode(0),
            ME.targets(DREADMAW),
            Resolve,
            ME.casts(CLEANSER),
            Resolve,
            mode(0),
            ME.targets(DREADMAW),
            Resolve,
            ME.casts(UNSUMMON),
            ME.targets(CLEANSER),
            Resolve,
            ME.controls(CLEANSER, 1),
            ME.casts(AFFLICTION),
            ME.targets(DREADMAW),
            Resolve,
            THEM.counters(DREADMAW, MINUS, 0),
            ME.casts(UNSUMMON),
            ME.targets(CLEANSER),
            Resolve,
            ME.controls(CLEANSER, 0),
            ME.casts(AFFLICTION),
            // It is the only creature left to target.
            Resolve,
            ME.done_picking(),
            THEM.counters(DREADMAW, MINUS, 1),
        ]),
    // CR 400.7: an object that changes zones becomes a new object.
    Scenario::new("A creature that leaves and returns can have counters again")
        .interaction(&[SHIFT, AFFLICTION, DREADMAW])
        .hand(P0, &[CLEANSER, SHIFT, AFFLICTION])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, SWAMP, SWAMP, SWAMP, DREADMAW])
        .actions(&[
            ME.casts(CLEANSER),
            Resolve,
            mode(0),
            ME.targets(DREADMAW),
            Resolve,
            ME.casts(SHIFT),
            ME.targets(DREADMAW),
            Resolve,
            ME.casts(AFFLICTION),
            ME.targets(DREADMAW),
            Resolve,
            ME.done_picking(),
            ME.counters(DREADMAW, MINUS, 1),
        ]),
    // See CR 122.5: a counter that can't be put on the second permanent isn't removed from the first.
    Scenario::new("A counter that can't be put on the creature stays where it is")
        .interaction(&[GROUNDS])
        .hand(P0, &[CLEANSER])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, GROUNDS])
        .permanents(P0, &[Permanent::new(BEARS).counters(PLUS, 1)])
        .battlefield(P1, &[SAMBAR])
        .actions(&[
            ME.casts(CLEANSER),
            Resolve,
            mode(0),
            ME.targets(SAMBAR),
            Resolve,
            ME.activates(GROUNDS, 1),
            ME.targets(BEARS),
            ME.targets(SAMBAR),
            Resolve,
            ME.counters(BEARS, PLUS, 1),
            THEM.counters(SAMBAR, PLUS, 0),
        ]),
    // Ruling: "If the cost of an ability ... requires putting counters on a creature ... affected by
    // Suncleanser, that cost can't be paid."
    Scenario::new("An ability whose cost puts a counter on the creature can't be activated")
        .interaction(&[DRUID])
        // A creature to cast, so that there is a priority to ask about.
        .hand(P0, &[CLEANSER, BEARS])
        .battlefield(P0, &[PLAINS, PLAINS, FOREST, FOREST, DRUID])
        .actions(&[
            ME.can_activate(DRUID, true),
            ME.casts(CLEANSER),
            Resolve,
            mode(0),
            ME.targets(DRUID),
            Resolve,
            ME.can_activate(DRUID, false),
        ]),
    // Ruling: "Damage from a source with infect has no effect on an affected creature or player. No
    // -1/-1 counters are put on creatures, and no damage is marked on them."
    Scenario::new("Damage with infect does nothing to the creature")
        .interaction(&[INFECTED])
        .hand(P0, &[CLEANSER])
        .battlefield(P0, &[PLAINS, PLAINS, BEARS])
        .battlefield(P1, &[INFECTED])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[FOREST; 3])
        .actions(&[
            ME.casts(CLEANSER),
            Resolve,
            mode(0),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::Blocker, INFECTED),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, INFECTED, 1),
            ME.counters(BEARS, MINUS, 0),
            ME.pt(BEARS, 2, 2),
        ]),
];

/// "Target opponent loses all counters. That player can't get counters for as long as this creature
/// remains on the battlefield."
const OF_A_PLAYER: &[Scenario] = &[
    // Ruling: "Players don't get poison counters and they don't lose life."
    Scenario::new("An opponent loses every counter and damage with infect gives them none")
        .interaction(&[INFECTED])
        .hand(P0, &[CLEANSER])
        .battlefield(P0, &[PLAINS, PLAINS, INFECTED])
        .player_counters(P1, &[counters(ENERGY, 3), counters(POISON, 9)])
        .player_counters(P0, &[counters(ENERGY, 1)])
        .actions(&[
            ME.casts(CLEANSER),
            Resolve,
            mode(1),
            Resolve,
            stack(0),
            THEM.player_counters(ENERGY, 0),
            THEM.player_counters(POISON, 0),
            ME.player_counters(ENERGY, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(INFECTED),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.player_counters(POISON, 0),
            THEM.life(20),
        ]),
    Scenario::new("An opponent gets energy only once Suncleanser has left")
        .interaction(&[ATTUNE, UNSUMMON])
        .hand(P0, &[CLEANSER])
        .battlefield(P0, &[PLAINS, PLAINS])
        .library(P0, &[PLAINS; 3])
        .hand(P1, &[ATTUNE, ATTUNE, UNSUMMON])
        .battlefield(P1, &[FOREST, FOREST, ISLAND])
        // No basic land is left to find, so the searches ask nothing.
        .library(P1, &[SAMBAR; 4])
        .actions(&[
            ME.casts(CLEANSER),
            Resolve,
            mode(1),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(ATTUNE),
            Resolve,
            THEM.player_counters(ENERGY, 0),
            THEM.casts(UNSUMMON),
            // Suncleanser is the only creature to target.
            Resolve,
            THEM.casts(ATTUNE),
            Resolve,
            THEM.player_counters(ENERGY, 2),
        ]),
    // "That player" is the target alone, not each opponent.
    POD.titled("Another opponent keeps their counters and gets new ones")
        .interaction(&[PROLOGUE, ADELINE, URZA, REKI])
        .hand(P0, &[CLEANSER, PROLOGUE])
        .battlefield(P0, &[PLAINS, PLAINS, ISLAND, ISLAND, ISLAND])
        .player_counters(P1, &[counters(ENERGY, 2)])
        .player_counters(P2, &[counters(ENERGY, 2)])
        .actions(&[
            ME.casts(CLEANSER),
            Resolve,
            mode(1),
            ME.targets_player(Player(P1)),
            Resolve,
            Player(P1).player_counters(ENERGY, 0),
            Player(P2).player_counters(ENERGY, 2),
            ME.casts(PROLOGUE),
            Resolve,
            Player(P1).player_counters(POISON, 0),
            Player(P2).player_counters(POISON, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(CLEANSER, OF_A_CREATURE), (CLEANSER, OF_A_PLAYER)];
