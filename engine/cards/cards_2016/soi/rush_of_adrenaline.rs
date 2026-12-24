// Generated from the card store by `just card header`: notes go below the end marker.
//! Rush of Adrenaline {R}
//! Instant
//!
//! Target creature gets +2/+1 and gains trample until end of turn.
// End of the generated card header.
// Provisional (unread 7db027b586ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RushOfAdrenaline
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
