// Generated from the card store by `just card header`: notes go below the end marker.
//! War-Torch Goblin {R}
//! Creature — Goblin Warrior, 1/1
//!
//! {R}, Sacrifice this creature: It deals 2 damage to target blocking creature.
// End of the generated card header.
// Phase draft f987ea420b10: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarTorchGoblin
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Blocking]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            }),
    ])
    .card();
