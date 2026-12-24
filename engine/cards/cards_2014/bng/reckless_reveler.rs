// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Reveler {1}{R}
//! Creature — Satyr, 2/1
//!
//! {R}, Sacrifice this creature: Destroy target artifact.
// End of the generated card header.
// Provisional (unread 9b52b4a6d77c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessReveler
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&destroy(target())),
    ])
    .card();
