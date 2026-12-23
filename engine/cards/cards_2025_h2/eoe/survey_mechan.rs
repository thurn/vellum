// Generated from the card store by `just card header`: notes go below the end marker.
//! Survey Mechan {4}
//! Artifact Creature — Robot, 1/3
//!
//! Flying
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! {10}, Sacrifice this creature: It deals 3 damage to any target. Target player draws three cards
//! and gains 3 life. This ability costs {X} less to activate, where X is the number of differently
//! named lands you control.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SurveyMechan
    .keywords(Keywords::FLYING.union(Keywords::HEXPROOF))
    .abilities(&[
        Ability::activated(Cost::of(mana("{10}"), &[CostPart::SACRIFICE]))
            .targeting(&[TargetSpec::any_target(), TargetSpec::player()])
            .effect(&sequence(&[
                deal_damage_to_any_target(3),
                draw(Players::Target(SpecIx::new(1)), 3),
                gain_life(Players::Target(SpecIx::new(1)), 3),
            ]))
            .costs_less_by(&Amount::Distinct(
                Quality::Name,
                &permanents(Filter::All(&[land(), yours()])),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
