// Generated from the card store by `just card header`: notes go below the end marker.
//! Smoldering Tar {2}{B}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, target player loses 1 life.
//! Sacrifice this enchantment: It deals 4 damage to target creature. Activate only as a sorcery.
// End of the generated card header.
// Phase draft a8f46bccef32: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SmolderingTar
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::player())
            .effect(&lose_life(target_player(), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
    ])
    .card();
