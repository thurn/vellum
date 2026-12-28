// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightcreep {B}{B}
//! Instant
//!
//! Until end of turn, all creatures become black and all lands become Swamps.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nightcreep
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(creature()),
            &[Modification::SetColors(Colors::BLACK)],
            Duration::EndOfTurn,
        ),
        modify(
            permanents(land()),
            &[Modification::SetLandTypes(BasicLandTypes::SWAMP)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
