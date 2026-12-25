// Generated from the card store by `just card header`: notes go below the end marker.
//! Stave Off {W}
//! Instant
//!
//! Target creature gains protection from the color of your choice until end of turn.
// End of the generated card header.
// Provisional (unread 3300ccb53ae7, rulings, ui): `just set debt` says what is left to settle.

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
