// Generated from the card store by `just card header`: notes go below the end marker.
//! Viridian Scout {3}{G}
//! Creature — Elf Warrior Scout, 1/2
//!
//! {2}{G}, Sacrifice this creature: It deals 2 damage to target creature with flying.
// End of the generated card header.
// Provisional (unread 4f4da0b47b2c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViridianScout
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{G}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            }),
    ])
    .card();
