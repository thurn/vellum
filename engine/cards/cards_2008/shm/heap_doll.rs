// Generated from the card store by `just card header`: notes go below the end marker.
//! Heap Doll {1}
//! Artifact Creature — Scarecrow, 1/1
//!
//! Sacrifice this creature: Exile target card from a graveyard.
// End of the generated card header.
// Provisional (unread 6cd4a46a51d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeapDoll
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&exile(target()))])
    .card();
