// Generated from the card store by `just card header`: notes go below the end marker.
//! Aetherjacket {3}
//! Artifact Creature — Thopter, 2/1
//!
//! Flying, vigilance
//! {2}, {T}, Sacrifice this creature: Destroy another target artifact. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 99978dc5889c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aetherjacket
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT)).other())
            .effect(&destroy(target())),
    ])
    .card();
