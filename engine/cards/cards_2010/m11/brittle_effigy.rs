// Generated from the card store by `just card header`: notes go below the end marker.
//! Brittle Effigy {1}
//! Artifact
//!
//! {4}, {T}, Exile this artifact: Exile target creature.
// End of the generated card header.
// Phase draft 451c480f6c4d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrittleEffigy
    .abilities(&[Ability::activated(Cost::of(
        mana("{4}"),
        &[CostPart::TAP, CostPart::This(CostAction::Exile)],
    ))
    .target(&TargetSpec::creature())
    .effect(&exile(target()))])
    .card();
