// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarpadian Simulacrum {R}
//! Artifact Creature — Goblin, 1/1
//!
//! Haste
//! {3}{R}, Sacrifice this creature: It deals 4 damage to target creature.
// End of the generated card header.
// Provisional (unread c2ee2fe20263, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SarpadianSimulacrum
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
    ])
    .card();
