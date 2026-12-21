// Generated from the card store by `just card header`: notes go below the end marker.
//! Elf Replica {3}
//! Artifact Creature — Elf, 2/2
//!
//! {1}{G}, Sacrifice this creature: Destroy target enchantment.
// End of the generated card header.
// Phase draft d24bd3d2e291: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElfReplica
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&destroy(target())),
    ])
    .card();
