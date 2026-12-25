//! Unearth that a static ability gives the cards in a graveyard, and an effect that asks whether a
//! permanent has unearth ([CR 702.84a](https://yawgatog.com/resources/magic-rules/#R70284a)).

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const MISHRA: &str = names::MISHRA_TAMER_OF_MAK_FAWA;
const EXCAVATION: &str = names::METICULOUS_EXCAVATION;
const MUTT: &str = names::SCRAPWORK_MUTT;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const BEARS: &str = props::GREEN_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;

/// "Each artifact card in your graveyard has unearth {1}{B}{R}."
const GIVEN: &[Scenario] = &[
    Scenario::new("An artifact card is unearthed, attacks at once and is exiled at the end step")
        .battlefield(P0, &[MISHRA, names::SWAMP, names::SWAMP, names::MOUNTAIN])
        .graveyard(P0, &[THOPTER, BEARS])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.can_activate(BEARS, false),
            ME.can_activate(THOPTER, true),
            ME.activates_given(THOPTER, 0),
            ME.has(Zone::Graveyard, THOPTER, 1),
            ME.tapped(names::SWAMP, 2),
            ME.tapped(names::MOUNTAIN, 1),
            Resolve,
            ME.controls(THOPTER, 1),
            ME.passes(),
            ME.attacks_with(THOPTER),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Exile, THOPTER, 1),
        ]),
    // "Your graveyard": an opponent's artifact card has no unearth on that opponent's own turn.
    Scenario::new("An artifact card in an opponent's graveyard gains no unearth")
        .permanents(P0, &[Permanent::new(MISHRA).tapped()])
        .battlefield(P1, &[names::SWAMP, names::SWAMP, names::MOUNTAIN])
        .hand(P1, &[names::ISLAND])
        .graveyard(P1, &[THOPTER])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.can_activate(THOPTER, false),
        ]),
    // The ability is on the stack independently of what gave it (see CR 113.7a), and its delayed
    // exile still comes.
    Scenario::new("An unearth resolves after the permanent that gave it has left")
        .interaction(&[SWORDS])
        .battlefield(
            P0,
            &[
                MISHRA,
                names::SWAMP,
                names::SWAMP,
                names::MOUNTAIN,
                names::PLAINS,
            ],
        )
        .hand(P0, &[SWORDS])
        .graveyard(P0, &[THOPTER, THOPTER])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.activates_given(THOPTER, 0),
            ME.casts(SWORDS),
            Resolve,
            ME.has(Zone::Exile, MISHRA, 1),
            Resolve,
            ME.controls(THOPTER, 1),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Exile, THOPTER, 1),
            ME.has(Zone::Graveyard, THOPTER, 1),
        ]),
];

/// "If it has unearth, instead exile it, then return that card to its owner's hand."
const EXCAVATED: &[Scenario] = &[
    // Exiling it is what the replacement of its unearth would do, so it is exiled and comes back
    // from there.
    Scenario::new("An unearthed permanent with unearth is exiled, then returned to hand")
        .interaction(&[MUTT])
        .battlefield(
            P0,
            &[
                EXCAVATION,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .graveyard(P0, &[MUTT])
        .actions(&[
            ME.activates(MUTT, 1),
            Resolve,
            Resolve,
            ME.controls(MUTT, 1),
            ME.activates(EXCAVATION, 0),
            ME.targets(MUTT),
            Resolve,
            ME.has(Zone::Hand, MUTT, 1),
            ME.has(Zone::Exile, MUTT, 0),
        ]),
    // Only a card in the graveyard has the unearth that Mishra gives, so the permanent is returned
    // to its owner's hand, and its unearth exiles it instead.
    Scenario::new("A permanent that was given unearth in the graveyard has none")
        .interaction(&[MISHRA])
        .battlefield(
            P0,
            &[
                EXCAVATION,
                MISHRA,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::SWAMP,
                names::SWAMP,
                names::MOUNTAIN,
            ],
        )
        .graveyard(P0, &[THOPTER])
        .actions(&[
            ME.activates_given(THOPTER, 0),
            Resolve,
            ME.controls(THOPTER, 1),
            ME.activates(EXCAVATION, 0),
            ME.targets(THOPTER),
            Resolve,
            ME.has(Zone::Exile, THOPTER, 1),
            ME.has(Zone::Hand, THOPTER, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(MISHRA, GIVEN), (EXCAVATION, EXCAVATED)];
