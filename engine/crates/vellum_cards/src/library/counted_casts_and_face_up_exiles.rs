//! A planeswalker that enters with a loyalty counter for each instant and sorcery spell its
//! controller cast this turn ([CR 614.1c]), a cost reduction that lasts until its player's next
//! turn ([CR 601.2f]), and a card exiled face down that a later ability turns face up
//! ([CR 406.3], [CR 607.2a]). Also a Case that solves by the same count of spells ([CR 720.3a]).
//!
//! [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
//! [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
//! [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
//! [CR 720.3a]: https://yawgatog.com/resources/magic-rules/#R7203a

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const RAL: &str = names::RAL_MONSOON_MAGE;
const PRODIGY: &str = names::RAL_LEYLINE_PRODIGY;
const AVACYN: &str = names::THE_CREATION_OF_AVACYN;
const RESONATOR: &str = names::STRIONIC_RESONATOR;
const LAB: &str = names::CASE_OF_THE_RANSACKED_LAB;
/// "Copy target instant or sorcery spell. You may choose new targets for the copy."
const COPIER: &str = names::REVERBERATE;
const BOLT: &str = names::LIGHTNING_BOLT;
const DIVINATION: &str = names::DIVINATION;
const BEARS: &str = props::GREEN_CREATURE.card;

/// A seed whose first flip is won.
const WON_SEED: u64 = 0;
/// A seed whose first flip is lost.
const LOST_SEED: u64 = 2;

const PRODIGY_AT_THREE: Permanent = Permanent::new(RAL)
    .transformed()
    .counters(CounterKind::Loyalty, 3);

/// "Ral enters with an additional loyalty counter on him for each instant and sorcery spell
/// you've cast this turn." It counts "any instant and sorcery spells you've cast that turn,
/// including ones that were countered, didn't resolve for other reasons, or are still on the
/// stack", as the ruling says: neither a creature spell nor one of an opponent's.
pub const COUNTERS_FOR_CASTS: &[Scenario] = &[
    Scenario::new("Ral counts a spell that resolved and the one still on the stack")
        .seed(WON_SEED)
        .interaction(&[BOLT])
        .battlefield(P0, &[names::MOUNTAIN; 4])
        .hand(P0, &[RAL, BOLT, BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(RAL),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.yes(),
            ME.controls(PRODIGY, 1),
            ME.has_loyalty(PRODIGY, 4),
            THEM.life(14),
        ]),
    Scenario::new("Ral counts a countered spell and not the spell that countered it")
        .seed(WON_SEED)
        .interaction(&[BOLT])
        .battlefield(P0, &[names::MOUNTAIN; 4])
        .hand(P0, &[RAL, BOLT, BOLT])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[names::COUNTERSPELL])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.passes(),
            THEM.casts(names::COUNTERSPELL),
            Resolve,
            THEM.life(20),
            ME.casts(RAL),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.yes(),
            ME.has_loyalty(PRODIGY, 4),
        ]),
    Scenario::new("Ral deals 1 damage to his controller after a lost flip")
        .seed(LOST_SEED)
        .interaction(&[BOLT])
        .battlefield(P0, &[RAL, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.life(19),
            ME.controls(RAL, 1),
        ]),
    Scenario::new("Ral stays a creature when his controller declines after a won flip")
        .seed(WON_SEED)
        .interaction(&[BOLT])
        .battlefield(P0, &[RAL, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.no(),
            ME.life(20),
            ME.creature(RAL, true),
        ]),
];

/// "To solve — You've cast four or more instant and sorcery spells this turn." The condition is
/// asked at its controller's end step ([CR 720.3a]). A spell cast before the Case entered counts,
/// and so does one that was countered. An opponent's spell, a permanent spell and a copy of a
/// spell don't ([CR 707.10]): "a copy of a spell isn't cast".
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
/// [CR 720.3a]: https://yawgatog.com/resources/magic-rules/#R7203a
pub const SOLVED_BY_CASTS: &[Scenario] = &[
    Scenario::new("A countered spell and one cast before the Case entered help to solve it")
        .interaction(&[BOLT])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::ISLAND,
            ],
        )
        .hand(P0, &[LAB, BOLT, BOLT, BOLT, BOLT, BOLT])
        .library(P0, &[names::FOREST; 3])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[names::COUNTERSPELL])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.passes(),
            THEM.casts(names::COUNTERSPELL),
            Resolve,
            THEM.life(20),
            ME.casts(LAB),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(11),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.has(Zone::Hand, names::FOREST, 1),
        ]),
    Scenario::new("A copy, a permanent spell and an opponent's spell don't help to solve the Case")
        .interaction(&[BOLT, COPIER])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::ISLAND,
            ],
        )
        .hand(P0, &[LAB, BOLT, BOLT, COPIER])
        .library(P0, &[names::FOREST; 3])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[names::COUNTERSPELL])
        .actions(&[
            ME.casts(LAB),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.passes(),
            THEM.casts(names::COUNTERSPELL),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(COPIER),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(14),
            advance_to(1, TurnStep::End),
            stack(0),
        ]),
    Scenario::new("An unsolved Case takes {1} off a sorcery and draws nothing for it")
        .interaction(&[DIVINATION])
        .battlefield(P0, &[LAB, names::ISLAND, names::ISLAND])
        .hand(P0, &[DIVINATION])
        .library(P0, &[names::FOREST; 4])
        .actions(&[
            ME.casts(DIVINATION),
            ME.tapped(names::ISLAND, 2),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, names::FOREST, 2),
        ]),
    Scenario::new("Four spells cast on an opponent's turn never solve the Case")
        .interaction(&[BOLT])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                LAB,
            ],
        )
        .hand(P0, &[BOLT; 4])
        .library(P0, &[names::FOREST; 3])
        .library(P1, &[names::PLAINS; 3])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            // The first resolves by itself, because neither player can do anything but pass.
            Resolve,
            Resolve,
            Resolve,
            THEM.life(8),
            advance_to(2, TurnStep::End),
            stack(0),
            advance_to(3, TurnStep::End),
            stack(0),
        ]),
];

/// "Until your next turn, instant and sorcery spells you cast cost {1} less to cast." The
/// reduction is no ability of Ral's, so it adds to one of a permanent and stays after he has left.
/// It ends as his controller's next turn begins, and takes nothing off a creature spell.
pub const CHEAPER_UNTIL_YOUR_NEXT_TURN: &[Scenario] = &[
    Scenario::new("Ral's +1 and Ral, Monsoon Mage each take {1} off a sorcery")
        .interaction(&[DIVINATION])
        .permanents(P0, &[PRODIGY_AT_THREE])
        .battlefield(P0, &[RAL, names::ISLAND])
        .hand(P0, &[DIVINATION])
        .actions(&[
            ME.activates(PRODIGY, 1),
            Resolve,
            ME.has_loyalty(PRODIGY, 4),
            ME.casts(DIVINATION),
            ME.tapped(names::ISLAND, 1),
        ]),
    Scenario::new("Ral's +1 leaves a creature spell at its cost")
        .permanents(P0, &[PRODIGY_AT_THREE])
        .battlefield(P0, &[names::FOREST, names::FOREST])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.activates(PRODIGY, 1),
            Resolve,
            ME.casts(BEARS),
            ME.tapped(names::FOREST, 2),
        ]),
    Scenario::new("Ral's +1 lasts through an opponent's turn after he has died")
        .interaction(&[names::HEROS_DOWNFALL, names::MURDER, names::WALL_OF_OMENS])
        .permanents(P0, &[PRODIGY_AT_THREE])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::WALL_OF_OMENS,
                names::WALL_OF_OMENS,
            ],
        )
        .hand(P0, &[names::MURDER, names::MURDER])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .battlefield(P1, &[names::SWAMP; 3])
        .hand(P1, &[names::HEROS_DOWNFALL])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.activates(PRODIGY, 1),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::HEROS_DOWNFALL),
            THEM.targets(PRODIGY),
            Resolve,
            ME.controls(PRODIGY, 0),
            THEM.passes(),
            ME.casts(names::MURDER),
            ME.tapped(names::SWAMP, 2),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(names::MURDER),
            ME.tapped(names::SWAMP, 3),
        ]),
];

const PRODIGY_AT_NINE: Permanent = Permanent::new(RAL)
    .transformed()
    .counters(CounterKind::Loyalty, 9);

/// Ral's other loyalty abilities: 2 damage divided among two targets, with a card drawn for a blue
/// permanent, and instants and sorceries cast for nothing from the eight cards exiled.
pub const DIVIDED_AND_FREE: &[Scenario] = &[
    Scenario::new("Ral's -2 deals 1 damage to each of two targets and draws for a blue permanent")
        .interaction(&[names::PRODIGAL_SORCERER, names::SAVANNAH_LIONS])
        .permanents(P0, &[PRODIGY_AT_THREE])
        .battlefield(P0, &[names::PRODIGAL_SORCERER])
        .battlefield(P1, &[names::SAVANNAH_LIONS])
        .library(P0, &[names::PLAINS, names::PLAINS])
        .actions(&[
            ME.activates(PRODIGY, 2),
            ME.target_count(2),
            ME.targets(names::SAVANNAH_LIONS),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
            THEM.has(Zone::Graveyard, names::SAVANNAH_LIONS, 1),
            ME.has_cards(Zone::Hand, 1),
            ME.has_loyalty(PRODIGY, 1),
        ]),
    Scenario::new("Ral's -2 draws nothing when Ral is the only blue permanent")
        .permanents(P0, &[PRODIGY_AT_THREE])
        .library(P0, &[names::PLAINS, names::PLAINS])
        .actions(&[
            ME.activates(PRODIGY, 2),
            ME.target_count(1),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Ral's -8 lets a sorcery be cast for nothing and leaves the other cards exiled")
        .interaction(&[DIVINATION])
        .permanents(P0, &[PRODIGY_AT_NINE])
        .library(
            P0,
            &[
                DIVINATION,
                BEARS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.activates(PRODIGY, 3),
            Resolve,
            ME.has_cards(Zone::Exile, 8),
            // A pass and the one spell: neither the creature card nor the land can be played.
            ME.deciding(DecisionKind::Priority, 2),
            ME.casts(DIVINATION),
            Resolve,
            ME.has(Zone::Hand, names::PLAINS, 2),
            ME.has_cards(Zone::Exile, 7),
        ]),
];

const SAGA_IN_HAND: Scenario = Scenario::setup()
    .battlefield(P0, &[names::SWAMP; 3])
    .hand(P0, &[AVACYN])
    .library(P1, &[names::PLAINS; 4]);

/// The Creation of Avacyn's three chapters: a card exiled face down, turned face up a turn later,
/// and put onto the battlefield or into its owner's hand the turn after. A face-down card in
/// exile is no creature card ([CR 406.3]), so one that chapter II did not turn up goes to the hand
/// with no question. Chapters II and III act on every card that chapter I exiled.
///
/// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
pub const TURNED_UP_IN_EXILE: &[Scenario] = &[
    SAGA_IN_HAND
        .titled("The Creation of Avacyn finds a creature, costs life and puts it into play")
        .library(P0, &[BEARS, names::PLAINS, names::PLAINS, names::PLAINS])
        .actions(&[
            ME.casts(AVACYN),
            Resolve,
            Resolve,
            ME.picks(BEARS),
            ME.has_cards(Zone::Exile, 1),
            ME.life(20),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.life(18),
            ME.has(Zone::Exile, BEARS, 1),
            advance_to(5, TurnStep::PrecombatMain),
            Resolve,
            ME.yes(),
            ME.controls(BEARS, 1),
            ME.has_cards(Zone::Exile, 0),
            ME.has(Zone::Graveyard, AVACYN, 1),
        ]),
    SAGA_IN_HAND
        .titled("The Creation of Avacyn puts a creature card that stays out of play into the hand")
        .library(P0, &[BEARS, names::PLAINS, names::PLAINS, names::PLAINS])
        .actions(&[
            ME.casts(AVACYN),
            Resolve,
            Resolve,
            ME.picks(BEARS),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            advance_to(5, TurnStep::PrecombatMain),
            Resolve,
            ME.no(),
            ME.controls(BEARS, 0),
            ME.has(Zone::Hand, BEARS, 1),
        ]),
    SAGA_IN_HAND
        .titled("The Creation of Avacyn takes no life for a card that is no creature card")
        .interaction(&[BOLT])
        .library(P0, &[BOLT, names::PLAINS, names::PLAINS, names::PLAINS])
        .actions(&[
            ME.casts(AVACYN),
            Resolve,
            Resolve,
            ME.picks(BOLT),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.life(20),
            ME.has(Zone::Exile, BOLT, 1),
            advance_to(5, TurnStep::PrecombatMain),
            Resolve,
            ME.has(Zone::Hand, BOLT, 1),
            stack(0),
        ]),
    Scenario::new("The Creation of Avacyn's copied first chapter exiles two cards for the others")
        .interaction(&[DIVINATION, RESONATOR])
        .battlefield(P0, &[names::SWAMP; 5])
        .permanents(P0, &[Permanent::new(RESONATOR)])
        .hand(P0, &[AVACYN])
        .library(
            P0,
            &[
                BEARS,
                DIVINATION,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .library(P1, &[names::PLAINS; 4])
        .actions(&[
            ME.casts(AVACYN),
            Resolve,
            ME.activates(RESONATOR, 0),
            Resolve,
            Resolve,
            ME.picks(BEARS),
            Resolve,
            ME.picks(DIVINATION),
            ME.has_cards(Zone::Exile, 2),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.life(15),
            advance_to(5, TurnStep::PrecombatMain),
            Resolve,
            ME.yes(),
            ME.controls(BEARS, 1),
            ME.has(Zone::Hand, DIVINATION, 1),
        ]),
    Scenario::new("The Creation of Avacyn returns a card its countered chapter left face down")
        .interaction(&[names::STIFLE])
        .battlefield(P0, &[names::SWAMP; 3])
        .hand(P0, &[AVACYN])
        .library(P0, &[BEARS, names::PLAINS, names::PLAINS, names::PLAINS])
        .battlefield(P1, &[names::ISLAND])
        .hand(P1, &[names::STIFLE])
        .library(P1, &[names::PLAINS; 4])
        .actions(&[
            ME.casts(AVACYN),
            Resolve,
            Resolve,
            ME.picks(BEARS),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            THEM.casts(names::STIFLE),
            ME.life(20),
            advance_to(5, TurnStep::PrecombatMain),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            ME.controls(BEARS, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (RAL, COUNTERS_FOR_CASTS),
    (RAL, CHEAPER_UNTIL_YOUR_NEXT_TURN),
    (RAL, DIVIDED_AND_FREE),
    (LAB, SOLVED_BY_CASTS),
    (AVACYN, TURNED_UP_IN_EXILE),
];
