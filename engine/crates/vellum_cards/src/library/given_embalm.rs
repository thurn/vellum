//! An ability an effect gives a card in a graveyard, whose cost is the card's mana cost
//! ([CR 702.128a](https://yawgatog.com/resources/magic-rules/#R702128a)).

use vellum_engine::card::Colors;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve, advance_to};

use crate::{names, props};

const WRAPPINGS: &str = names::CURSECLOTH_WRAPPINGS;
const BEARS: &str = props::GREEN_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;

const EMBALMS: &[Scenario] = &[
    // The token is a Zombie, so the artifact's own static ability gives it +1/+1.
    Scenario::new("A card that gains embalm is embalmed for its own mana cost")
        .battlefield(P0, &[WRAPPINGS, names::FOREST, names::FOREST])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.activates(WRAPPINGS, 1),
            Resolve,
            ME.activates_given(BEARS, 0),
            ME.has(Zone::Exile, BEARS, 1),
            ME.tapped(names::FOREST, 2),
            Resolve,
            ME.controls(BEARS, 1),
            ME.token_pt(BEARS, 3, 3),
            ME.colored(Zone::Battlefield, BEARS, Colors::WHITE),
        ]),
    // A mana cost of {0} is a mana cost, unlike none
    // ([CR 118.6](https://yawgatog.com/resources/magic-rules/#R1186)).
    Scenario::new("A card whose mana cost is {0} is embalmed for nothing")
        .battlefield(P0, &[WRAPPINGS])
        .graveyard(P0, &[THOPTER])
        .actions(&[
            ME.activates(WRAPPINGS, 1),
            Resolve,
            ME.activates_given(THOPTER, 0),
            Resolve,
            ME.token_pt(THOPTER, 1, 3),
        ]),
    Scenario::new("The embalm a card gained ends with the turn")
        .battlefield(P0, &[WRAPPINGS])
        .graveyard(P0, &[THOPTER])
        .library(P0, &[names::ISLAND; 3])
        .actions(&[
            ME.activates(WRAPPINGS, 1),
            Resolve,
            ME.can_activate(THOPTER, true),
            advance_to(3, TurnStep::PrecombatMain),
            ME.can_activate(THOPTER, false),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(WRAPPINGS, EMBALMS)];
