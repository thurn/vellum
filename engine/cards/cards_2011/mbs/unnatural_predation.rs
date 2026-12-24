// Generated from the card store by `just card header`: notes go below the end marker.
//! Unnatural Predation {G}
//! Instant
//!
//! Target creature gets +1/+1 and gains trample until end of turn.
// End of the generated card header.
// Provisional (unread 33691ec3e4fd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnnaturalPredation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
