//! Linked abilities ([CR 607](https://yawgatog.com/resources/magic-rules/#R607)).

use vellum_engine::Zone;
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, THEM};

use crate::tokens::ROGUE_TOKEN;
use crate::{names, props};

/// The 2/2 token that Pinnacle Starcage creates.
const ROBOT_TOKEN: &str = "Robot Token";
const ALARM: &str = names::RAISE_THE_ALARM;
const SOLDIER_TOKEN: &str = "Soldier Token";
const STARCAGE: &str = names::PINNACLE_STARCAGE;
const CONVERTER: &str = names::CURRENCY_CONVERTER;

/// A card another object's effect exiled is not among the cards exiled with this one
/// ([CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)): "The second ability
/// refers only to cards in the exile zone that were put there as a result of an instruction
/// to exile them in the first ability." So the ability that puts one of them into a
/// graveyard finds none.
pub const SCENARIOS: &[Scenario] =
    &[
        Scenario::new("A card exiled by another permanent is not exiled with this one")
            .permanents(
                P0,
                &[Permanent::new(CONVERTER), Permanent::new(names::PLAINS)],
            )
            .hand(P0, &[props::ARTIFACT.card, names::ISLAND])
            .library(P0, &[names::PLAINS])
            .permanents(P1, &[Permanent::new(props::VANILLA.card)])
            .library(P1, &[names::PLAINS])
            .actions(&[
                Action::cast(P0, props::ARTIFACT.card),
                // The artifact, then its trigger, whose one target is the creature.
                Action::Resolve,
                Action::Resolve,
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(props::VANILLA.card),
                    count: 1,
                }),
                Action::activate(P0, CONVERTER, 2),
                Action::Resolve,
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(props::VANILLA.card),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: ROGUE_TOKEN,
                    count: 0,
                }),
            ]),
    ];

/// Cards exiled "until this artifact leaves the battlefield" are exiled with it too
/// ([CR 607.2a]), so another of its abilities finds them. Moved to a graveyard, a card has
/// nothing left to return as the artifact leaves (see CR 610.3).
///
/// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
pub const EXILED_UNTIL: &[Scenario] = &[
    Scenario::new("each card exiled until a permanent leaves is exiled with it")
        .battlefield(P0, &[names::PLAINS; 13])
        .interaction(&[ALARM])
        .hand(P0, &[ALARM, STARCAGE])
        .permanents(
            P1,
            &[
                Permanent::new(props::VANILLA.card),
                Permanent::new(props::EQUIPMENT.card),
                Permanent::new(props::FLIER.card),
            ],
        )
        .actions(&[
            Action::cast(P0, ALARM),
            Action::Resolve,
            ME.controls(SOLDIER_TOKEN, 2),
            Action::cast(P0, STARCAGE),
            Action::Resolve,
            Action::Resolve,
            THEM.has(Zone::Exile, props::VANILLA.card, 1),
            THEM.has(Zone::Exile, props::EQUIPMENT.card, 1),
            THEM.controls(props::FLIER.card, 1),
            ME.controls(SOLDIER_TOKEN, 0),
            ME.activates(STARCAGE, 1),
            Action::Resolve,
            THEM.has(Zone::Graveyard, props::VANILLA.card, 1),
            THEM.has(Zone::Graveyard, props::EQUIPMENT.card, 1),
            // One for each card, and none for the tokens.
            ME.controls(ROBOT_TOKEN, 2),
            ME.has(Zone::Graveyard, STARCAGE, 1),
            THEM.controls(props::VANILLA.card, 0),
        ]),
    Scenario::new("cards exiled until a permanent leaves return if it leaves first")
        .interaction(&[names::NATURALIZE, ALARM])
        .battlefield(P0, &[names::PLAINS; 13])
        // The instant gives its owner a choice while an ability is on the stack.
        .hand(P0, &[ALARM, STARCAGE])
        .battlefield(P1, &[props::VANILLA.card, names::FOREST, names::FOREST])
        .hand(P1, &[names::NATURALIZE])
        .actions(&[
            Action::cast(P0, STARCAGE),
            Action::Resolve,
            Action::Resolve,
            THEM.has(Zone::Exile, props::VANILLA.card, 1),
            ME.activates(STARCAGE, 1),
            ME.passes(),
            THEM.casts(names::NATURALIZE),
            Action::Resolve,
            THEM.controls(props::VANILLA.card, 1),
            Action::Resolve,
            ME.controls(ROBOT_TOKEN, 0),
            THEM.controls(props::VANILLA.card, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::CURRENCY_CONVERTER, SCENARIOS),
    (STARCAGE, EXILED_UNTIL),
];
