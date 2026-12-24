// Generated from the card store by `just card header`: notes go below the end marker.
//! Breach {2}{B}
//! Instant
//!
//! Target creature gets +2/+0 and gains fear until end of turn. (It can't be blocked except by
//! artifact creatures and/or black creatures.)
// End of the generated card header.
// Provisional (unread 9e7cb87ee10d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Breach
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FEAR),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
