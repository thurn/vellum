// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Lyrist {G}
//! Creature — Elf, 1/1
//!
//! {G}, {T}, Sacrifice this creature: Destroy target enchantment.
// End of the generated card header.
// Phase draft 02df87e07307: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishLyrist
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&destroy(target())),
    ])
    .card();
