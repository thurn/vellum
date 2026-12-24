// Generated from the card store by `just card header`: notes go below the end marker.
//! War-Torch Goblin {R}
//! Creature — Goblin Warrior, 1/1
//!
//! {R}, Sacrifice this creature: It deals 2 damage to target blocking creature.
// End of the generated card header.
// Provisional (unread f987ea420b10, rulings, ui): `just set debt` says what is left to settle.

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
