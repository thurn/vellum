// Generated from the card store by `just card header`: notes go below the end marker.
//! Cathar Commando {1}{W}
//! Creature — Human Soldier, 3/1
//!
//! Flash
//! {1}, Sacrifice this creature: Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (unread e2f8a807ac0f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CatharCommando
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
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
