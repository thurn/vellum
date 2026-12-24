// Generated from the card store by `just card header`: notes go below the end marker.
//! Frazzle {3}{U}
//! Instant
//!
//! Counter target nonblue spell.
// End of the generated card header.
// Provisional (unread f5998cc1e39c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Frazzle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Not(&Filter::Colors(Colors::BLUE)),
        ))
        .effect(&counter(target()))])
    .card();
