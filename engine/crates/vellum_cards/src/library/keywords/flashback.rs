//! Flashback ([CR 702.34](https://yawgatog.com/resources/magic-rules/#R70234)).

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const NEWT: &str = names::ARCHMAGES_NEWT;
const BOLT: &str = names::LIGHTNING_BOLT;
/// A 3/3, which saddles 3 alone.
const RIDER: &str = props::GREEN_WHITE_CREATURE.card;

/// A sorcery card that gains flashback is cast from its owner's graveyard for its mana cost,
/// and exiled as it resolves
/// ([CR 702.34a](https://yawgatog.com/resources/magic-rules/#R70234a)): "If the flashback
/// cost was paid, exile this card instead of putting it anywhere else any time it would
/// leave the stack."
pub const SCENARIOS: &[Scenario] =
    &[
        Scenario::new("A sorcery that gains flashback is cast from the graveyard and exiled")
            .permanents(
                P0,
                &[
                    Permanent::new(names::ISLAND),
                    Permanent::new(names::ISLAND),
                    Permanent::new(names::PLAINS),
                    Permanent::new(names::PLAINS),
                ],
            )
            .hand(P0, &[names::SNAPCASTER_MAGE])
            .graveyard(P0, &[props::SORCERY.card])
            .library(P0, &[names::ISLAND])
            .library(P1, &[names::PLAINS, names::PLAINS])
            .actions(&[
                Action::cast(P0, names::SNAPCASTER_MAGE),
                // Snapcaster Mage, then its trigger, whose one target is the sorcery.
                Action::Resolve,
                Action::Resolve,
                // Its one target is that creature, whose controller gains 3 life.
                Action::cast(P0, props::SORCERY.card),
                Action::Resolve,
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(props::SORCERY.card),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: None,
                    count: 0,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 23,
                }),
            ]),
    ];

/// An instant granted flashback can respond to another spell. The session tests check
/// its movement from the graveyard to the stack.
pub const INSTANT_RESPONSE: &[Scenario] =
    &[
        Scenario::new("Snapcaster Mage: flashback a counterspell, then exile it")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::ISLAND; 4])
            .hand(P0, &[names::SNAPCASTER_MAGE])
            .graveyard(P0, &[names::COUNTERSPELL])
            .battlefield(P1, &[names::ISLAND; 3])
            .hand(P1, &[names::TIMETWISTER, names::PLAINS])
            .library(P1, &[names::PLAINS])
            .actions(&[
                THEM.casts(names::TIMETWISTER),
                ME.casts(names::SNAPCASTER_MAGE),
                // Snapcaster, then its trigger, which no one can respond to.
                Resolve,
                THEM.passes(),
                // Counterspell resolves at once: neither player can respond.
                ME.casts(names::COUNTERSPELL),
                THEM.has(Zone::Graveyard, names::TIMETWISTER, 1),
                ME.has(Zone::Exile, names::COUNTERSPELL, 1),
                ME.has(Zone::Graveyard, names::COUNTERSPELL, 0),
            ]),
    ];

pub const RETURN_TO_HAND: &[Scenario] =
    &[
        Scenario::new("Returning a spell cast with flashback exiles it instead")
            .interaction(&[names::REPRIEVE])
            .battlefield(P0, &[names::ISLAND, names::ISLAND, names::PLAINS])
            .hand(P0, &[names::SNAPCASTER_MAGE, names::ISLAND])
            .graveyard(P0, &[props::SORCERY.card])
            .battlefield(P1, &[names::PLAINS; 2])
            .hand(P1, &[names::REPRIEVE])
            .actions(&[
                ME.casts(names::SNAPCASTER_MAGE),
                Resolve,
                Resolve,
                ME.casts(props::SORCERY.card),
                THEM.casts(names::REPRIEVE),
                ME.has(Zone::Exile, props::SORCERY.card, 1),
                ME.has(Zone::Hand, props::SORCERY.card, 0),
                THEM.has(Zone::Graveyard, names::REPRIEVE, 1),
            ]),
    ];

/// The attack of Archmage's Newt that deals combat damage to the other player.
const NEWT_DEALS_DAMAGE: [Action; 4] = [
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(NEWT),
    advance_to(1, TurnStep::CombatDamage),
];

/// "That card gains flashback {0} until end of turn instead if this creature is saddled." The card
/// asks whether it is saddled as the ability resolves, a card with flashback for its mana cost and
/// flashback {0} is cast for nothing, and an additional cost is still paid.
pub const FOR_A_COST: &[Scenario] = &[
    Scenario::new("Archmage's Newt unsaddled gives flashback for the mana cost")
        .interaction(&[BOLT])
        .battlefield(P0, &[NEWT, names::MOUNTAIN])
        .graveyard(P0, &[BOLT])
        .actions(&[
            NEWT_DEALS_DAMAGE[0],
            NEWT_DEALS_DAMAGE[1],
            NEWT_DEALS_DAMAGE[2],
            NEWT_DEALS_DAMAGE[3],
            THEM.life(18),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(15),
            ME.tapped(names::MOUNTAIN, 1),
            ME.has(Zone::Exile, BOLT, 1),
        ]),
    Scenario::new("Archmage's Newt saddled gives flashback {0}")
        .interaction(&[names::DIVINATION])
        .battlefield(P0, &[NEWT, RIDER, names::ISLAND])
        .graveyard(P0, &[names::DIVINATION])
        .library(P0, &[names::PLAINS, names::PLAINS, names::PLAINS])
        .actions(&[
            ME.activates(NEWT, 1),
            Resolve,
            NEWT_DEALS_DAMAGE[0],
            NEWT_DEALS_DAMAGE[1],
            NEWT_DEALS_DAMAGE[2],
            NEWT_DEALS_DAMAGE[3],
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(names::DIVINATION),
            Resolve,
            ME.has(Zone::Hand, names::PLAINS, 2),
            ME.tapped(names::ISLAND, 0),
            ME.has(Zone::Exile, names::DIVINATION, 1),
        ]),
    Scenario::new("a card given flashback for its mana cost and then flashback {0} is free")
        .interaction(&[BOLT, names::SNAPCASTER_MAGE])
        .battlefield(P0, &[NEWT, RIDER, names::ISLAND, names::ISLAND])
        .hand(P0, &[names::SNAPCASTER_MAGE])
        .graveyard(P0, &[BOLT])
        .actions(&[
            ME.casts(names::SNAPCASTER_MAGE),
            Resolve,
            Resolve,
            ME.activates(NEWT, 1),
            ME.picks(RIDER),
            Resolve,
            NEWT_DEALS_DAMAGE[0],
            NEWT_DEALS_DAMAGE[1],
            NEWT_DEALS_DAMAGE[2],
            NEWT_DEALS_DAMAGE[3],
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(15),
            ME.has(Zone::Exile, BOLT, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::SNAPCASTER_MAGE, INSTANT_RESPONSE),
    (names::SNAPCASTER_MAGE, SCENARIOS),
    (names::SNAPCASTER_MAGE, RETURN_TO_HAND),
    (NEWT, FOR_A_COST),
];
