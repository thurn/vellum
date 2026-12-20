// Generated from the card store by `just card header`: notes go below the end marker.
//! Awaken the Bear {2}{G}
//! Instant
//!
//! Target creature gets +3/+3 and gains trample until end of turn.
// End of the generated card header.
// Phase draft a51d0bcc0eb2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AwakenTheBear
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
