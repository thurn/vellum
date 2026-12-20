// Generated from the card store by `just card header`: notes go below the end marker.
//! Cathar Commando {1}{W}
//! Creature — Human Soldier, 3/1
//!
//! Flash
//! {1}, Sacrifice this creature: Destroy target artifact or enchantment.
// End of the generated card header.
// Phase draft e2f8a807ac0f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
