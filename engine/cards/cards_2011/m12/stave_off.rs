// Generated from the card store by `just card header`: notes go below the end marker.
//! Stave Off {W}
//! Instant
//!
//! Target creature gains protection from the color of your choice until end of turn.
// End of the generated card header.
// Phase draft 3300ccb53ae7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StaveOff
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddProtection(Protection::ChosenColor)],
            Duration::EndOfTurn,
        ))])
    .card();
