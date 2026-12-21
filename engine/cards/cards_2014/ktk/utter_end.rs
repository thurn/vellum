// Generated from the card store by `just card header`: notes go below the end marker.
//! Utter End {2}{W}{B}
//! Instant
//!
//! Exile target nonland permanent.
// End of the generated card header.
// Phase draft 5facf6b2f9ec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UtterEnd
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&exile(target()))])
    .card();
