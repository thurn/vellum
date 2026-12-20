// Generated from the card store by `just card header`: notes go below the end marker.
//! Double Cleave {1}{R/W}
//! Instant
//!
//! Target creature gains double strike until end of turn. (It deals both first-strike and regular
//! combat damage.)
// End of the generated card header.
// Phase draft a57269b44535: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoubleCleave
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .card();
