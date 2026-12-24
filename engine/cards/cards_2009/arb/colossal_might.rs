// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossal Might {R}{G}
//! Instant
//!
//! Target creature gets +4/+2 and gains trample until end of turn.
// End of the generated card header.
// Provisional (unread ecb0388360e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColossalMight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(4, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
