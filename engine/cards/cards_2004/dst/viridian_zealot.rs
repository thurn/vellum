// Generated from the card store by `just card header`: notes go below the end marker.
//! Viridian Zealot {G}{G}
//! Creature — Elf Warrior, 2/1
//!
//! {1}{G}, Sacrifice this creature: Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (unread 9dd74c8c84e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViridianZealot
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
