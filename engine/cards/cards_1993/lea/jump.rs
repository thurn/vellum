// Generated from the card store by `just card header`: notes go below the end marker.
//! Jump {U}
//! Instant
//!
//! Target creature gains flying until end of turn.
// End of the generated card header.
// Phase draft f4424866b58b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Jump
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
