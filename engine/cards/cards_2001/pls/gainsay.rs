// Generated from the card store by `just card header`: notes go below the end marker.
//! Gainsay {1}{U}
//! Instant
//!
//! Counter target blue spell.
// End of the generated card header.
// Provisional (unread 63584a3fdca6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gainsay
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Colors(Colors::BLUE),
        ))
        .effect(&counter(target()))])
    .card();
