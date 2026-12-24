// Generated from the card store by `just card header`: notes go below the end marker.
//! Massive Might {G}
//! Instant
//!
//! Target creature gets +2/+2 and gains trample until end of turn.
// End of the generated card header.
// Provisional (unread c54358896201, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MassiveMight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
