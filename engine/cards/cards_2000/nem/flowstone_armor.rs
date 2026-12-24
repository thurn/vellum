// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Armor {3}
//! Artifact
//!
//! You may choose not to untap this artifact during your untap step.
//! {3}, {T}: Target creature gets +1/-1 for as long as this artifact remains tapped.
// End of the generated card header.
// Provisional (unread 022d764dec81, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneArmor
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, -1)],
                Duration::WhileSource(SourceBound::TAPPED),
            )),
    ])
    .card();
