// Generated from the card store by `just card header`: notes go below the end marker.
//! Silk Net {G}
//! Instant
//!
//! Target creature gets +1/+1 and gains reach until end of turn. (It can block creatures with
//! flying.)
// End of the generated card header.
// Phase draft e5391b1dc697: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilkNet
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::REACH),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
