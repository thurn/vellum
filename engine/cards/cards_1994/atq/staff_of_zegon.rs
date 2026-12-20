// Generated from the card store by `just card header`: notes go below the end marker.
//! Staff of Zegon {4}
//! Artifact
//!
//! {3}, {T}: Target creature gets -2/-0 until end of turn.
// End of the generated card header.
// Phase draft 1fba29042136: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
