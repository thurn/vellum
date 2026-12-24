// Generated from the card store by `just card header`: notes go below the end marker.
//! Guttural Response {R/G}
//! Instant
//!
//! Counter target blue instant spell.
// End of the generated card header.
// Provisional (unread 36e7d363b537, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GutturalResponse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::All(&[Filter::Types(Types::INSTANT), Filter::Colors(Colors::BLUE)]),
        ))
        .effect(&counter(target()))])
    .card();
