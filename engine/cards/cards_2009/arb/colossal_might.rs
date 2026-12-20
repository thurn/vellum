// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossal Might {R}{G}
//! Instant
//!
//! Target creature gets +4/+2 and gains trample until end of turn.
// End of the generated card header.
// Phase draft ecb0388360e4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
