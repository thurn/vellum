// Generated from the card store by `just card header`: notes go below the end marker.
//! Waste Away {4}{B}
//! Instant
//!
//! As an additional cost to cast this spell, discard a card.
//! Target creature gets -5/-5 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WasteAway
    .additional_cost(&[CostPart::discard(Filter::Any)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-5, -5)],
            Duration::EndOfTurn,
        ))])
    .card();
