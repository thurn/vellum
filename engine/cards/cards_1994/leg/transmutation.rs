// Generated from the card store by `just card header`: notes go below the end marker.
//! Transmutation {1}{B}
//! Instant
//!
//! Switch target creature's power and toughness until end of turn.
// End of the generated card header.
// Provisional (unread ee2094b4e1aa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Transmutation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::SwitchPt],
            Duration::EndOfTurn,
        ))])
    .card();
