// Generated from the card store by `just card header`: notes go below the end marker.
//! Undergrowth Leopard {1}{G}
//! Creature — Cat, 2/2
//!
//! Vigilance
//! {1}, Sacrifice this creature: Destroy target artifact or enchantment.
// End of the generated card header.
// Phase draft 7b1f62918dd7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndergrowthLeopard
    .keywords(Keywords::VIGILANCE)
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
