// Generated from the card store by `just card header`: notes go below the end marker.
//! Elf Replica {3}
//! Artifact Creature — Elf, 2/2
//!
//! {1}{G}, Sacrifice this creature: Destroy target enchantment.
// End of the generated card header.
// Provisional (unread d24bd3d2e291, rulings, ui): `just set debt` says what is left to settle.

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
