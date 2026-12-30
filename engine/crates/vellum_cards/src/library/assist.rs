//! Assist ([CR 702.132a](https://yawgatog.com/resources/magic-rules/#R702132a)): "the player you
//! chose may pay for any amount of the generic mana in the spell's total cost." The scenarios of
//! the cards that have it show the ordinary cast. These show what changes the total.

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

const PLAN: &str = names::GAME_PLAN;
const SPHERE: &str = names::SPHERE_OF_RESISTANCE;
const ISLAND: &str = names::ISLAND;

/// "If an effect changes the cost of the spell, the amount that player may pay will be more or less
/// than the amount in the spell's reminder text."
pub const RAISED: &[Scenario] =
    &[
        Scenario::new("a cost increase is generic mana that the player who assists may pay")
            .interaction(&[SPHERE])
            .hand(P0, &[PLAN])
            .library(P0, &[ISLAND; 7])
            .library(P1, &[ISLAND; 7])
            .battlefield(P0, &[ISLAND, SPHERE])
            .battlefield(P1, &[ISLAND; 6])
            .actions(&[
                ME.casts(PLAN),
                THEM.chooses_number(6),
                ME.tapped(ISLAND, 1),
                THEM.tapped(ISLAND, 6),
                Resolve,
                ME.has(Zone::Exile, PLAN, 1),
            ]),
    ];

pub static BY_CARD: &[(&str, &[Scenario])] = &[(PLAN, RAISED)];
