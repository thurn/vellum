// Generated from the card store by `just card header`: notes go below the end marker.
//! Bedrock Tortoise {3}{G}
//! Creature — Turtle, 0/6
//!
//! During your turn, creatures you control have hexproof.
//! Each creature you control with toughness greater than its power assigns combat damage equal to
//! its toughness rather than its power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BedrockTortoise
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::rule_change(&assigns_combat_damage(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::stat(Stat::Toughness, Comparison::MoreThan, StatValue::OwnPower),
            ])),
            Assigns::Toughness,
        )),
    ])
    .card();
