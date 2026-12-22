// Generated from the card store by `just card header`: notes go below the end marker.
//! Viridian Scout {3}{G}
//! Creature — Elf Warrior Scout, 1/2
//!
//! {2}{G}, Sacrifice this creature: It deals 2 damage to target creature with flying.
// End of the generated card header.
// Phase draft 4f4da0b47b2c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
