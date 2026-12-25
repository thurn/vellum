//! "Create your choice of a [token], a [token], or a [token]"
//! ([`vellum_card::ChoiceEffect::CreateOneOf`]) and "Sacrifice three artifact tokens with different
//! names" ([`vellum_card::CostPart::sacrifice_different_names`]).

use vellum_engine::DecisionKind;
use vellum_engine::Zone;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve, stack};

use crate::names;
use crate::tokens::{BLOOD_TOKEN, CLUE_TOKEN, FOOD_TOKEN};

const FONT: &str = names::TRANSMUTATION_FONT;
const PROCESSION: &str = names::ANOINTED_PROCESSION;
const DISENCHANT: &str = names::DISENCHANT;
const STONE: &str = names::MIND_STONE;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;

/// The token is chosen as the ability resolves, among all three
/// ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)).
const ONE_OF_THREE: &[Scenario] = &[
    Scenario::new("Transmutation Font creates the Food its controller chooses")
        .battlefield(P0, &[FONT])
        .actions(&[
            ME.activates(FONT, 0),
            Resolve,
            ME.chooses_token(FOOD_TOKEN),
            ME.controls(FOOD_TOKEN, 1),
            ME.controls(BLOOD_TOKEN, 0),
            ME.controls(CLUE_TOKEN, 0),
        ]),
    // The ability asks though the Font that had it is gone.
    Scenario::new("Transmutation Font's ability asks after the Font has left")
        .interaction(&[DISENCHANT])
        .battlefield(P0, &[FONT, PLAINS, PLAINS])
        .hand(P0, &[DISENCHANT])
        .actions(&[
            ME.activates(FONT, 0),
            ME.casts(DISENCHANT),
            Resolve,
            ME.has(Zone::Graveyard, FONT, 1),
            stack(1),
            Resolve,
            ME.chooses_token(CLUE_TOKEN),
            ME.controls(CLUE_TOKEN, 1),
        ]),
    // The chosen token is created as any other is, so what replaces its creation applies.
    Scenario::new("Anointed Procession doubles the token Transmutation Font creates")
        .interaction(&[PROCESSION])
        .battlefield(P0, &[FONT, PROCESSION])
        .actions(&[
            ME.activates(FONT, 0),
            Resolve,
            ME.chooses_token(FOOD_TOKEN),
            ME.controls(FOOD_TOKEN, 2),
            ME.controls(CLUE_TOKEN, 0),
        ]),
];

/// No two of the three share a name
/// ([CR 201.2b](https://yawgatog.com/resources/magic-rules/#R2012b)).
const DIFFERENT_NAMES: &[Scenario] = &[Scenario::new(
    "Transmutation Font sacrifices a Food, a Clue and a Blood and finds an artifact",
)
.interaction(&[STONE])
.battlefield(P0, &[FONT, FONT, FONT, FONT, FONT, ISLAND, ISLAND, ISLAND])
.library(P0, &[ISLAND, STONE, ISLAND])
.actions(&[
    // Four other Fonts make the tokens, for the oracles start no game with one.
    ME.activates(FONT, 0),
    Resolve,
    ME.chooses_token(FOOD_TOKEN),
    ME.activates(FONT, 0),
    Resolve,
    ME.chooses_token(FOOD_TOKEN),
    ME.activates(FONT, 0),
    Resolve,
    ME.chooses_token(CLUE_TOKEN),
    ME.activates(FONT, 0),
    Resolve,
    ME.chooses_token(BLOOD_TOKEN),
    ME.activates(FONT, 1),
    ME.picks(FOOD_TOKEN),
    // The other Food is offered no more.
    ME.deciding(DecisionKind::ChooseObject, 2),
    ME.picks(CLUE_TOKEN),
    ME.controls(FOOD_TOKEN, 1),
    ME.controls(CLUE_TOKEN, 0),
    ME.controls(BLOOD_TOKEN, 0),
    ME.tapped(ISLAND, 3),
    Resolve,
    ME.picks_up_to(STONE),
    ME.controls(STONE, 1),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(FONT, ONE_OF_THREE), (FONT, DIFFERENT_NAMES)];
