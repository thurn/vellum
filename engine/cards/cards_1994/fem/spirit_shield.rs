// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit Shield {3}
//! Artifact
//!
//! You may choose not to untap this artifact during your untap step.
//! {2}, {T}: Target creature gets +0/+2 for as long as this artifact remains tapped.
// End of the generated card header.
// Provisional (unread 8e0ac8b0921e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritShield
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(0, 2)],
                Duration::WhileSource(SourceBound::TAPPED),
            )),
    ])
    .card();
