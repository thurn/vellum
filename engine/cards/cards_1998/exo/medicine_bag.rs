// Generated from the card store by `just card header`: notes go below the end marker.
//! Medicine Bag {3}
//! Artifact
//!
//! {1}, {T}, Discard a card: Regenerate target creature.
// End of the generated card header.
// Phase draft 7c7de1999d35: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MedicineBag
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&regenerate(target()))])
    .card();
