// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodtallow Candle {1}
//! Artifact
//!
//! {6}, {T}, Sacrifice this artifact: Target creature gets -5/-5 until end of turn.
// End of the generated card header.
// Phase draft 01eae0b87146: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodtallowCandle
    .abilities(&[
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-5, -5)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
