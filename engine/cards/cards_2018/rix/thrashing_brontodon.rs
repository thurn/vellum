// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrashing Brontodon {1}{G}{G}
//! Creature — Dinosaur, 3/4
//!
//! {1}, Sacrifice this creature: Destroy target artifact or enchantment.
// End of the generated card header.
// Phase draft 66d6f829b1f5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrashingBrontodon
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
