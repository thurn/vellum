// Generated from the card store by `just card header`: notes go below the end marker.
//! Shape the Sands {G}
//! Instant
//!
//! Target creature gets +0/+5 and gains reach until end of turn. (It can block creatures with
//! flying.)
// End of the generated card header.
// Provisional (unread 6c865aafc954, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShapeTheSands
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(0, 5),
                Modification::AddKeywords(Keywords::REACH),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
