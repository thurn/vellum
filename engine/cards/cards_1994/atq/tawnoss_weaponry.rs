// Generated from the card store by `just card header`: notes go below the end marker.
//! Tawnos's Weaponry {2}
//! Artifact
//!
//! You may choose not to untap this artifact during your untap step.
//! {2}, {T}: Target creature gets +1/+1 for as long as this artifact remains tapped.
// End of the generated card header.
// Phase draft 0d6af5aab2d1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TawnossWeaponry
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::WhileSource(SourceBound::TAPPED),
            )),
    ])
    .card();
