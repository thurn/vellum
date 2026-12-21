// Generated from the card store by `just card header`: notes go below the end marker.
//! Endoskeleton {2}
//! Artifact
//!
//! You may choose not to untap this artifact during your untap step.
//! {2}, {T}: Target creature gets +0/+3 for as long as this artifact remains tapped.
// End of the generated card header.
// Phase draft 425cf09a5027: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Endoskeleton
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(0, 3)],
                Duration::WhileSource(SourceBound::TAPPED),
            )),
    ])
    .card();
