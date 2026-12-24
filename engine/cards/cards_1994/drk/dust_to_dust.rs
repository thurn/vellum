// Generated from the card store by `just card header`: notes go below the end marker.
//! Dust to Dust {1}{W}{W}
//! Sorcery
//!
//! Exile two target artifacts.
// End of the generated card header.
// Phase draft bee0512f97a9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DustToDust
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&exile(target()))])
    .card();
