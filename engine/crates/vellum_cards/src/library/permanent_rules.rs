//! Rules changed about some permanents and players: entries that trigger nothing of the opponents'
//! ([CR 603.6a]), abilities activated as though a creature had haste ([CR 302.6]), one attacker for
//! a planeswalker each combat ([CR 508.1c]), two loyalty abilities in a turn ([CR 606.3]) and one
//! poison counter a turn ([CR 614.1a]).
//!
//! [CR 302.6]: https://yawgatog.com/resources/magic-rules/#R3026
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 603.6a]: https://yawgatog.com/resources/magic-rules/#R6036a
//! [CR 606.3]: https://yawgatog.com/resources/magic-rules/#R6063
//! [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const NORN: &str = names::ELESH_NORN_MOTHER_OF_MACHINES;
const TYVAR: &str = names::TYVAR_JUBILANT_BRAWLER;
const WANDERER: &str = names::THE_ETERNAL_WANDERER;
const KAITO: &str = names::KAITO_DANCING_SHADOW;
const MELIRA: &str = names::MELIRA_THE_LIVING_CURE;

const BEARS: &str = props::GREEN_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
const WARDEN: &str = names::SOUL_WARDEN;
const VISIONARY: &str = names::ELVISH_VISIONARY;
const ELVES: &str = names::LLANOWAR_ELVES;
const PINGER: &str = names::PRODIGAL_SORCERER;
const INFECTED: &str = names::GLISTENER_ELF;
const PRISON: &str = names::GHOSTLY_PRISON;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;

/// "If a permanent entering causes a triggered ability of a permanent you control to trigger, that
/// ability triggers an additional time. Permanents entering don't cause abilities of permanents
/// your opponents control to trigger."
const ONLY_YOURS: &[Scenario] = &[
    Scenario::new("An opponent's creature entering triggers none of their own abilities")
        .interaction(&[WARDEN, VISIONARY])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[NORN])
        .battlefield(P1, &[WARDEN, FOREST, FOREST])
        .hand(P1, &[VISIONARY])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            THEM.casts(VISIONARY),
            Resolve,
            stack(0),
            THEM.life(20),
            THEM.has(Zone::Hand, ISLAND, 0),
        ]),
    Scenario::new("An opponent's creature entering triggers your ability twice")
        .interaction(&[WARDEN])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[NORN, WARDEN])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.life(22),
        ]),
    Scenario::new("Your creature entering triggers only your side's abilities")
        .interaction(&[WARDEN])
        .battlefield(P0, &[NORN, FOREST, FOREST])
        .battlefield(P1, &[WARDEN])
        .hand(P0, &[BEARS])
        .actions(&[ME.casts(BEARS), Resolve, stack(0), THEM.life(20)]),
];

/// "You may activate abilities of creatures you control as though those creatures had haste."
const AS_THOUGH_HASTY: &[Scenario] = &[
    Scenario::new("A creature that just entered taps for mana to cast a spell")
        .interaction(&[ELVES])
        .battlefield(P0, &[TYVAR, FOREST, FOREST])
        .hand(P0, &[ELVES, BEARS])
        .actions(&[
            ME.casts(ELVES),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.tapped(ELVES, 1),
        ]),
    Scenario::new("An opponent's creature that just entered can't use its {T} ability")
        .interaction(&[PINGER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[TYVAR])
        .permanents(P1, &[Permanent::new(PINGER).sick()])
        // A spell to cast, so that the opponent is asked for an action.
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[THEM.can_activate(PINGER, false)]),
    Scenario::new("Your creature that just entered uses its {T} ability")
        .interaction(&[PINGER])
        .battlefield(P0, &[TYVAR])
        .permanents(P0, &[Permanent::new(PINGER).sick()])
        .actions(&[
            ME.activates(PINGER, 0),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
        ]),
];

/// "No more than one creature can attack The Eternal Wanderer each combat."
const ONE_ATTACKER: &[Scenario] = &[
    Scenario::new("A second creature can attack only the player")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[WANDERER])
        .battlefield(P1, &[BEARS, SAMBAR])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.chooses(DecisionKind::AttackTarget, WANDERER),
            // There is no question of what the second creature attacks.
            THEM.attacks_with(SAMBAR),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(18),
            ME.has_loyalty(WANDERER, 3),
        ]),
    Scenario::new("With a cost to attack the player, one creature attacks for free")
        .interaction(&[PRISON])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[WANDERER, PRISON])
        .battlefield(P1, &[BEARS, SAMBAR])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // It can't pay to attack the player, so it is asked nothing, and the other creature
            // has nothing left to attack.
            THEM.attacks_with(BEARS),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            ME.has_loyalty(WANDERER, 3),
        ]),
];

/// "Exile up to one target artifact or creature. Return that card to the battlefield under its
/// owner's control at the beginning of that player's next end step."
const OWNERS_END_STEP: &[Scenario] = &[
    Scenario::new("An opponent's creature returns at the opponent's next end step")
        .battlefield(P0, &[WANDERER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(WANDERER, 1),
            ME.target_count(1),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            // Your own end step passes first.
            advance_to(2, TurnStep::Upkeep),
            THEM.has(Zone::Exile, BEARS, 1),
            advance_to(2, TurnStep::End),
            Resolve,
            THEM.controls(BEARS, 1),
        ]),
    Scenario::new("Your own creature returns at your end step this turn")
        .battlefield(P0, &[WANDERER, BEARS])
        .actions(&[
            ME.activates(WANDERER, 1),
            ME.target_count(1),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
];

/// "For each player, choose a creature that player controls. Each player sacrifices all creatures
/// they control not chosen this way."
const ONE_CREATURE_EACH: &[Scenario] =
    &[
        Scenario::new("Each player keeps the creature the controller chose")
            .battlefield(P0, &[WANDERER, BEARS, SAMBAR])
            .battlefield(P1, &[BEARS, SAMBAR])
            .actions(&[
                ME.activates(WANDERER, 4),
                Resolve,
                ME.picks(BEARS),
                ME.picks(SAMBAR),
                ME.controls(BEARS, 1),
                ME.controls(SAMBAR, 0),
                THEM.controls(BEARS, 0),
                THEM.controls(SAMBAR, 1),
            ]),
    ];

/// "Whenever one or more creatures you control deal combat damage to a player, you may return one
/// of them to its owner's hand. If you do, you may activate loyalty abilities of Kaito twice this
/// turn rather than only once."
const TWICE_THIS_TURN: &[Scenario] = &[
    Scenario::new("After a creature is returned, two loyalty abilities are activated")
        .battlefield(P0, &[KAITO, BEARS, SAMBAR])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(SAMBAR),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.yes(),
            ME.picks(BEARS),
            ME.has(Zone::Hand, BEARS, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.activates(KAITO, 2),
            Resolve,
            ME.activates(KAITO, 2),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 2),
            ME.can_activate(KAITO, false),
        ]),
    Scenario::new("With no creature returned, one loyalty ability is activated")
        .battlefield(P0, &[KAITO, BEARS])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.no(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.activates(KAITO, 2),
            Resolve,
            ME.can_activate(KAITO, false),
        ]),
    Scenario::new("An ability activated before combat leaves one more")
        .battlefield(P0, &[KAITO, BEARS])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(KAITO, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.yes(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.activates(KAITO, 3),
            Resolve,
            ME.can_activate(KAITO, false),
        ]),
];

/// "If you would get one or more poison counters, instead you get one poison counter and you can't
/// get additional poison counters this turn."
const ONE_POISON: &[Scenario] = &[
    Scenario::new("Two creatures with infect give one poison counter")
        .interaction(&[INFECTED])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[MELIRA])
        .battlefield(P1, &[INFECTED, INFECTED])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(INFECTED),
            THEM.attacks_with(INFECTED),
            // Its controller could exile Melira now, and doesn't.
            ME.passes(),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::PostcombatMain),
            ME.player_counters(CounterKind::Poison, 1),
            ME.life(20),
        ]),
    Scenario::new("The other player gets poison counters as usual")
        .interaction(&[INFECTED])
        .battlefield(P0, &[MELIRA, INFECTED, INFECTED])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(INFECTED),
            ME.attacks_with(INFECTED),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.player_counters(CounterKind::Poison, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (NORN, ONLY_YOURS),
    (TYVAR, AS_THOUGH_HASTY),
    (WANDERER, ONE_ATTACKER),
    (WANDERER, OWNERS_END_STEP),
    (WANDERER, ONE_CREATURE_EACH),
    (KAITO, TWICE_THIS_TURN),
    (MELIRA, ONE_POISON),
];
