// Generated from the card store by `just card header`: notes go below the end marker.
//! Interjection {W}
//! Instant
//!
//! Target creature gets +2/+2 and gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 8041e0b5a0ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Interjection
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
