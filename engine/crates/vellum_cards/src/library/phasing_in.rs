//! "Whenever ~ or another Spirit you control becomes the target of a spell, it phases out" and
//! "phases in" ([`vellum_card::TriggerEvent::BecomesTargetOfSpellPermanent`],
//! [`vellum_card::TriggerEvent::PhasesIn`]), and the keyword phasing
//! ([`vellum_card::Keywords::PHASING`]).

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const KING: &str = names::KING_OF_THE_OATHBREAKERS;
const TOKEN: &str = "Spirit Token";
/// A Spirit that is no legend.
const SPIRIT: &str = props::FLIER.card;
const BEARS: &str = props::GREEN_CREATURE.card;
/// A sorcery that puts a target creature into its owner's library, whose controller gains 3 life.
const OUST: &str = props::SORCERY.card;
/// "{T}: This creature deals 1 damage to any target."
const PINGER: &str = names::PRODIGAL_SORCERER;
const PLAINS: &str = names::PLAINS;
/// A 6/5 whose only ability is phasing, complete from the card store.
const CROCODILE: &str = names::SANDBAR_CROCODILE;
/// "Enchanted creature gets +1/+2."
const HOLY_STRENGTH: &str = names::HOLY_STRENGTH;
const CLONE: &str = names::CLONE;
const ISLAND: &str = names::ISLAND;

/// The spell has no legal target left once the King has phased out, and the untap step brings the
/// King back before its controller untaps ([CR 502.1]).
///
/// [CR 502.1]: https://yawgatog.com/resources/magic-rules/#R5021
const TARGETED: &[Scenario] = &[
    Scenario::new(
        "King of the Oathbreakers phases out of a spell and makes a Spirit as it returns",
    )
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[KING])
    .battlefield(P1, &[PLAINS])
    .hand(P1, &[OUST])
    .library(P0, &[PLAINS, PLAINS])
    .actions(&[
        THEM.casts(OUST),
        stack(2),
        Resolve,
        ME.controls(KING, 0),
        Resolve,
        ME.life(20),
        // The ability triggers in the untap step and is put on the stack in the upkeep.
        advance_to(3, TurnStep::Upkeep),
        ME.controls(KING, 1),
        stack(1),
        Resolve,
        ME.controls(TOKEN, 1),
        ME.tapped(TOKEN, 1),
    ]),
    Scenario::new("Another Spirit phases out, and only it is back in its controller's untap step")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[KING, SPIRIT])
        .battlefield(P1, &[PLAINS])
        .hand(P1, &[OUST])
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[
            THEM.casts(OUST),
            THEM.targets(SPIRIT),
            stack(2),
            Resolve,
            ME.controls(SPIRIT, 0),
            ME.controls(KING, 1),
            Resolve,
            advance_to(3, TurnStep::Upkeep),
            ME.controls(SPIRIT, 1),
            Resolve,
            ME.controls(TOKEN, 1),
            stack(0),
        ]),
    Scenario::new(
        "King of the Oathbreakers and the Spirit that phases in with it each make a token",
    )
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[KING, SPIRIT])
    .battlefield(P1, &[PLAINS, PLAINS])
    .hand(P1, &[OUST, OUST])
    .library(P0, &[PLAINS, PLAINS])
    .actions(&[
        THEM.casts(OUST),
        THEM.targets(SPIRIT),
        Resolve,
        Resolve,
        THEM.casts(OUST),
        // The King is the only creature left to target.
        Resolve,
        Resolve,
        ME.controls(KING, 0),
        ME.controls(SPIRIT, 0),
        // To the upkeep of player 0's turn, where both abilities go on the stack.
        THEM.passes(),
        ME.chooses(DecisionKind::TriggerOrder, KING),
        advance_to(3, TurnStep::PrecombatMain),
        ME.controls(KING, 1),
        ME.controls(SPIRIT, 1),
        ME.controls(TOKEN, 2),
    ]),
];

/// An ability that targets is no spell, a creature that is no Spirit is not named, and neither is
/// an opponent's Spirit.
const NOT_TARGETED: &[Scenario] = &[
    Scenario::new("An ability that targets King of the Oathbreakers doesn't phase it out")
        .interaction(&[PINGER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[KING])
        .battlefield(P1, &[PINGER])
        .actions(&[
            THEM.activates(PINGER, 0),
            THEM.targets(KING),
            stack(1),
            Resolve,
            ME.controls(KING, 1),
        ]),
    Scenario::new("A creature that is no Spirit doesn't phase out beside King of the Oathbreakers")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[KING, BEARS])
        .battlefield(P1, &[PLAINS])
        .hand(P1, &[OUST])
        .actions(&[
            THEM.casts(OUST),
            THEM.targets(BEARS),
            stack(1),
            Resolve,
            ME.controls(BEARS, 0),
            ME.life(23),
        ]),
    Scenario::new("An opponent's Spirit doesn't phase out for King of the Oathbreakers")
        .battlefield(P0, &[KING, PLAINS])
        .battlefield(P1, &[SPIRIT])
        .hand(P0, &[OUST])
        .actions(&[
            ME.casts(OUST),
            ME.targets(SPIRIT),
            stack(1),
            Resolve,
            THEM.controls(SPIRIT, 0),
            THEM.life(23),
        ]),
];

/// The King was tapped as it phased out. It phases in before its controller untaps their
/// permanents ([CR 502.1]), so it can attack that turn.
///
/// [CR 502.1]: https://yawgatog.com/resources/magic-rules/#R5021
const UNTAPPED: &[Scenario] =
    &[
        Scenario::new("King of the Oathbreakers phases in untapped by its controller's untap step")
            .at(2, P1, TurnStep::PrecombatMain)
            .permanents(P0, &[Permanent::new(KING).tapped()])
            .battlefield(P1, &[PLAINS])
            .hand(P1, &[OUST])
            .library(P0, &[PLAINS, PLAINS])
            .actions(&[
                THEM.casts(OUST),
                Resolve,
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                ME.tapped(KING, 0),
                Resolve,
                ME.controls(TOKEN, 1),
                ATTACK,
                ME.passes(),
                ME.attacks_with(KING),
                advance_to(3, TurnStep::PostcombatMain),
                THEM.life(17),
            ]),
    ];

const ATTACK: Action = advance_to(3, TurnStep::BeginningOfCombat);

/// The keyword phases a permanent out in one untap step of its controller and in again in the
/// next ([CR 702.26a]), together with what is attached to it ([CR 702.26g]). No other player's
/// untap step moves it.
///
/// [CR 702.26a]: https://yawgatog.com/resources/magic-rules/#R70226a
/// [CR 702.26g]: https://yawgatog.com/resources/magic-rules/#R70226g
const KEYWORD: &[Scenario] = &[
    Scenario::new("Sandbar Crocodile phases out on one turn of its controller and in on the next")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[CROCODILE])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[PLAINS; 4])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            ME.controls(CROCODILE, 0),
            advance_to(4, TurnStep::Upkeep),
            ME.controls(CROCODILE, 0),
            advance_to(5, TurnStep::Upkeep),
            ME.controls(CROCODILE, 1),
            // It can attack in the turn it phases in.
            advance_to(5, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CROCODILE),
            advance_to(5, TurnStep::PostcombatMain),
            THEM.life(14),
        ]),
    Scenario::new("An opponent's Aura phases out and in with Sandbar Crocodile")
        .interaction(&[HOLY_STRENGTH])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[CROCODILE])
        .battlefield(P1, &[PLAINS])
        .hand(P1, &[HOLY_STRENGTH])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[PLAINS; 4])
        .actions(&[
            THEM.casts(HOLY_STRENGTH),
            Resolve,
            ME.pt(CROCODILE, 7, 7),
            advance_to(3, TurnStep::Upkeep),
            ME.controls(CROCODILE, 0),
            THEM.controls(HOLY_STRENGTH, 0),
            advance_to(4, TurnStep::Upkeep),
            THEM.controls(HOLY_STRENGTH, 0),
            advance_to(5, TurnStep::Upkeep),
            THEM.controls(HOLY_STRENGTH, 1),
            ME.pt(CROCODILE, 7, 7),
        ]),
    Scenario::new("An opponent's Clone of Sandbar Crocodile phases out in its own controller's step")
        .interaction(&[CLONE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[CROCODILE])
        .battlefield(P1, &[ISLAND; 4])
        .hand(P1, &[CLONE])
        .library(P0, &[PLAINS; 4])
        .library(P1, &[PLAINS; 4])
        .actions(&[
            THEM.casts(CLONE),
            Resolve,
            THEM.picks_up_to(CROCODILE),
            THEM.controls(CROCODILE, 1),
            advance_to(3, TurnStep::Upkeep),
            ME.controls(CROCODILE, 0),
            THEM.controls(CROCODILE, 1),
            advance_to(4, TurnStep::Upkeep),
            ME.controls(CROCODILE, 0),
            THEM.controls(CROCODILE, 0),
            advance_to(5, TurnStep::Upkeep),
            ME.controls(CROCODILE, 1),
            THEM.controls(CROCODILE, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (KING, TARGETED),
    (KING, NOT_TARGETED),
    (KING, UNTAPPED),
    (CROCODILE, KEYWORD),
];
