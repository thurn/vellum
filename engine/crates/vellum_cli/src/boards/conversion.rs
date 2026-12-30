//! Boards that exercise converted casts and in-place conversion from both seats.

use vellum_card_names::names::{
    CHANDRA_TORCH_OF_DEFIANCE, GOLDBUG_HUMANITYS_ALLY, GRIZZLY_BEARS, ISLAND, PLAINS,
    REACH_THROUGH_MISTS, STRIONIC_RESONATOR,
};
use vellum_engine::TurnStep;
use vellum_scenario::{Action, P0, P1, Scenario};

use super::shorthand::LANDS;

const CONVERTED_CAST: Scenario = Scenario::new("ways-cast-converted")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[GOLDBUG_HUMANITYS_ALLY])
    .battlefield(P1, &[GRIZZLY_BEARS, ISLAND])
    .library(P0, LANDS)
    .library(P1, LANDS);

pub(super) const CONVERSION: &[Scenario] = &[
    CONVERTED_CAST.battlefield(P0, &[PLAINS, ISLAND, ISLAND]),
    CONVERTED_CAST
        .titled("ways-cast-converted-only")
        .battlefield(P0, &[PLAINS, ISLAND]),
    Scenario::new("ways-cast-converted-offer")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[CHANDRA_TORCH_OF_DEFIANCE, PLAINS, ISLAND, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS, ISLAND])
        .library(P0, &[GOLDBUG_HUMANITYS_ALLY, ISLAND, PLAINS])
        .library(P1, LANDS)
        .actions(&[
            Action::activate(P0, CHANDRA_TORCH_OF_DEFIANCE, 0),
            Action::Resolve,
        ]),
    Scenario::new("conversion-duplicate-trigger")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                GOLDBUG_HUMANITYS_ALLY,
                STRIONIC_RESONATOR,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .battlefield(P1, &[GRIZZLY_BEARS, ISLAND])
        .hand(P0, &[REACH_THROUGH_MISTS, REACH_THROUGH_MISTS])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, REACH_THROUGH_MISTS),
            Action::Resolve,
            Action::cast(P0, REACH_THROUGH_MISTS),
            Action::activate(P0, STRIONIC_RESONATOR, 0),
            Action::Resolve,
            Action::Resolve,
            Action::Resolve,
            Action::Resolve,
        ]),
];
