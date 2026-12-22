// Generated from the card store by `just card header`: notes go below the end marker.
//! Priest of Iroas {R}
//! Creature — Human Cleric, 1/1
//!
//! {3}{W}, Sacrifice this creature: Destroy target enchantment.
// End of the generated card header.
// Phase draft 26f9ce4dc569: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PriestOfIroas
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{W}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&destroy(target())),
    ])
    .card();
