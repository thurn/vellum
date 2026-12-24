// Generated from the card store by `just card header`: notes go below the end marker.
//! Mighty Leap {1}{W}
//! Instant
//!
//! Target creature gets +2/+2 and gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 1bf68320b063, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MightyLeap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
