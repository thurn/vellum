// Generated from the card store by `just card header`: notes go below the end marker.
//! Brittle Effigy {1}
//! Artifact
//!
//! {4}, {T}, Exile this artifact: Exile target creature.
// End of the generated card header.
// Provisional (unread 451c480f6c4d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrittleEffigy
    .abilities(&[Ability::activated(Cost::of(
        mana("{4}"),
        &[CostPart::TAP, CostPart::This(CostAction::Exile)],
    ))
    .target(&TargetSpec::creature())
    .effect(&exile(target()))])
    .card();
