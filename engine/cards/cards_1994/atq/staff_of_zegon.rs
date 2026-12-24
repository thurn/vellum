// Generated from the card store by `just card header`: notes go below the end marker.
//! Staff of Zegon {4}
//! Artifact
//!
//! {3}, {T}: Target creature gets -2/-0 until end of turn.
// End of the generated card header.
// Provisional (unread 1fba29042136, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StaffOfZegon
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-2, 0)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
