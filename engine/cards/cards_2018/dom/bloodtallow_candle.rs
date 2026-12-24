// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodtallow Candle {1}
//! Artifact
//!
//! {6}, {T}, Sacrifice this artifact: Target creature gets -5/-5 until end of turn.
// End of the generated card header.
// Provisional (unread 01eae0b87146, rulings, ui): `just set debt` says what is left to settle.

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
