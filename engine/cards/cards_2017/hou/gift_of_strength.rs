// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of Strength {1}{G}
//! Instant
//!
//! Target creature gets +3/+3 and gains reach until end of turn.
// End of the generated card header.
// Phase draft 237803b39b5c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiftOfStrength
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::REACH),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
