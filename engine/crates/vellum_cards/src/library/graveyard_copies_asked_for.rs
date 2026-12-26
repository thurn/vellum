//! Cards asked for by embalm or eternalize ([`vellum_card::Filter::HasEmbalm`],
//! [`vellum_card::Filter::HasEternalize`]), and triggers on activating either ability
//! ([`vellum_card::Act::ActivatesEmbalm`], [`vellum_card::Act::ActivatesEternalize`]).

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const VIZIER: &str = names::VIZIER_OF_THE_ANOINTED;
/// "Embalm {W}", a 1/1 for {W}.
const CAT: &str = names::SACRED_CAT;
/// "Eternalize {4}{U}{U}", a 1/1 for {U}.
const COMBATANT: &str = names::PROVEN_COMBATANT;
/// "Unearth {1}{R}", another ability activated from a graveyard.
const MUTT: &str = names::SCRAPWORK_MUTT;
/// "{T}: Target creature card in your graveyard gains embalm until end of turn."
const WRAPPINGS: &str = names::CURSECLOTH_WRAPPINGS;
const BEARS: &str = props::GREEN_CREATURE.card;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;

const ASKED_FOR: &[Scenario] = &[
    Scenario::new("Vizier of the Anointed finds a creature card with embalm")
        .interaction(&[CAT])
        .battlefield(P0, &[ISLAND; 4])
        .hand(P0, &[VIZIER])
        .library(P0, &[BEARS, CAT, PLAINS])
        .actions(&[
            ME.casts(VIZIER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.picks_up_to(CAT),
            ME.has(Zone::Graveyard, CAT, 1),
            ME.has_cards(Zone::Library, 2),
        ]),
    Scenario::new("Vizier of the Anointed finds a creature card with eternalize")
        .interaction(&[COMBATANT])
        .battlefield(P0, &[ISLAND; 4])
        .hand(P0, &[VIZIER])
        .library(P0, &[BEARS, COMBATANT, PLAINS])
        .actions(&[
            ME.casts(VIZIER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.picks_up_to(COMBATANT),
            ME.has(Zone::Graveyard, COMBATANT, 1),
            ME.has_cards(Zone::Library, 2),
        ]),
];

const ACTIVATED: &[Scenario] = &[
    // The card is exiled as a cost, and the trigger resolves before the ability does.
    Scenario::new("Vizier of the Anointed draws before the embalm it saw resolves")
        .interaction(&[CAT])
        .battlefield(P0, &[VIZIER, PLAINS])
        .graveyard(P0, &[CAT])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(CAT, 0),
            ME.has(Zone::Exile, CAT, 1),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
            ME.controls(CAT, 0),
            Resolve,
            ME.controls(CAT, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Two Viziers of the Anointed each draw for one eternalize")
        .interaction(&[COMBATANT])
        .battlefield(
            P0,
            &[
                VIZIER, VIZIER, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .graveyard(P0, &[COMBATANT])
        .library(P0, &[PLAINS; 3])
        .actions(&[
            ME.activates(COMBATANT, 0),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, PLAINS, 2),
            Resolve,
            ME.token_pt(COMBATANT, 4, 4),
        ]),
    Scenario::new("Vizier of the Anointed draws for an embalm that an effect gave a card")
        .interaction(&[WRAPPINGS])
        .battlefield(P0, &[VIZIER, WRAPPINGS, FOREST, FOREST])
        .graveyard(P0, &[BEARS])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(WRAPPINGS, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 0),
            ME.activates_given(BEARS, 0),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
            ME.controls(BEARS, 0),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Vizier of the Anointed ignores an unearth")
        .interaction(&[MUTT])
        .battlefield(P0, &[VIZIER, names::MOUNTAIN, names::MOUNTAIN])
        .graveyard(P0, &[MUTT])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[ME.activates(MUTT, 1), Resolve, ME.controls(MUTT, 1)]),
    Scenario::new("Vizier of the Anointed ignores an opponent's embalm")
        .interaction(&[CAT])
        .permanents(P0, &[Permanent::new(VIZIER).tapped()])
        .battlefield(P1, &[PLAINS])
        .graveyard(P1, &[CAT])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.activates(CAT, 0),
            Resolve,
            THEM.controls(CAT, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// This module's scenarios by the card they show, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(VIZIER, ASKED_FOR), (VIZIER, ACTIVATED)];
