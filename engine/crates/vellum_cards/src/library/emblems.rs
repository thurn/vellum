//! Emblems ([CR 114](https://yawgatog.com/resources/magic-rules/#R114)).

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const TEFERI: &str = names::TEFERI_HERO_OF_DOMINARIA;

/// An emblem is its player's, not its source's
/// ([CR 114.2](https://yawgatog.com/resources/magic-rules/#R1142)): "The emblem is both owned
/// and controlled by that player." The planeswalker that made it is put into its owner's
/// graveyard with no loyalty left, and the emblem's ability triggers on that player's next
/// draw all the same.
pub const SCENARIOS: &[Scenario] =
    &[
        Scenario::new("An emblem's ability triggers after the permanent that made it is gone")
            .permanents(
                P0,
                &[Permanent::new(TEFERI).counters(CounterKind::Loyalty, 8)],
            )
            .library(P0, &[names::ISLAND, names::ISLAND])
            .permanents(
                P1,
                &[
                    Permanent::new(props::ARTIFACT.card),
                    Permanent::new(names::ISLAND),
                ],
            )
            .library(P1, &[names::ISLAND])
            .actions(&[
                Action::activate(P0, TEFERI, 2),
                Action::Resolve,
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(TEFERI),
                    count: 1,
                }),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::Upkeep,
                },
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Target, props::ARTIFACT.card),
                Action::Resolve,
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(props::ARTIFACT.card),
                    count: 1,
                }),
            ]),
    ];

const HUORN: &str = names::ENRAGED_HUORN;
const WURM: &str = names::CRAW_WURM;

/// The Ring tempts a player each time Enraged Huorn enters (CR 701.54a), and its emblem gains
/// its next ability each time (CR 701.54c): two temptations make the Ring-bearer, chosen both
/// times, loot as it attacks.
pub const RING_TEMPTS_TWICE: &[Scenario] =
    &[
        Scenario::new("The Ring tempts twice, and the Ring-bearer loots as it attacks")
            .battlefield(
                P0,
                &[
                    WURM,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                ],
            )
            .hand(P0, &[HUORN, HUORN])
            .library(P0, &[names::ISLAND, names::ISLAND])
            .actions(&[
                ME.casts(HUORN),
                Resolve,
                Resolve,
                Action::choose(P0, DecisionKind::ChooseObject, WURM),
                ME.ring_level(1),
                ME.casts(HUORN),
                Resolve,
                Resolve,
                Action::choose(P0, DecisionKind::ChooseObject, WURM),
                ME.ring_level(2),
                ME.ring_bearer(Some(WURM)),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::pass(P0),
                ME.attacks_with(WURM),
                Resolve,
                ME.has(Zone::Graveyard, names::ISLAND, 1),
            ]),
    ];

/// The Ring's abilities from its second level on (CR 701.54c), with a Hill Giant as the
/// Ring-bearer. Every card that makes the Ring tempt its player creates the emblem, and these
/// exercise its abilities in each such card's check, which plays no other card's scenarios. The
/// emblem is in a game only through such a card, here the Enraged Huorn in
/// the opponent's hand.
pub const RING_LEVELS: &[Scenario] = &[
    // "Whenever your Ring-bearer attacks, draw a card, then discard a card."
    Scenario::new("The Ring's Ring-bearer loots as it attacks")
        .interaction(&[HUORN])
        .battlefield(P0, &[names::HILL_GIANT])
        .ring_level(P0, 2)
        .ring_bearer(P0, names::HILL_GIANT)
        .hand(P1, &[HUORN])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(names::HILL_GIANT),
            // The card drawn is the only one in hand, so it is the one discarded.
            Resolve,
            ME.has(Zone::Graveyard, names::ISLAND, 1),
            ME.has(Zone::Hand, names::ISLAND, 0),
        ]),
    // "Whenever your Ring-bearer becomes blocked by a creature, that creature's controller
    // sacrifices it at end of combat." The 1/4 survives the Hill Giant's 3 damage, so only the
    // Ring puts it into the graveyard.
    Scenario::new("The creature blocking the Ring-bearer is sacrificed at end of combat")
        .interaction(&[HUORN])
        .battlefield(P0, &[names::HILL_GIANT])
        .ring_level(P0, 3)
        .ring_bearer(P0, names::HILL_GIANT)
        .hand(P1, &[HUORN])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .battlefield(P1, &[names::HORNED_TURTLE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(names::HILL_GIANT),
            Action::choose(P1, DecisionKind::Blocker, names::HORNED_TURTLE),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, names::HORNED_TURTLE, 1),
            ME.has(Zone::Graveyard, names::HILL_GIANT, 0),
        ]),
    // "Whenever your Ring-bearer deals combat damage to a player, each opponent loses 3 life."
    Scenario::new("Each opponent loses 3 life as the Ring-bearer connects")
        .interaction(&[HUORN])
        .battlefield(P0, &[names::HILL_GIANT])
        .ring_level(P0, 4)
        .ring_bearer(P0, names::HILL_GIANT)
        .hand(P1, &[HUORN])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(names::HILL_GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::TEFERI_HERO_OF_DOMINARIA, SCENARIOS),
    (names::ENRAGED_HUORN, RING_TEMPTS_TWICE),
    (vellum_card::designations::RING_NAME, RING_LEVELS),
];
