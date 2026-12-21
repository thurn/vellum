// Generated from the card store by `just card header`: notes go below the end marker.
//! Crackling Club {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+0.
//! Sacrifice this Aura: It deals 1 damage to target creature.
// End of the generated card header.
// Phase draft b86efa777650: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CracklingClub
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
    ])
    .card();
