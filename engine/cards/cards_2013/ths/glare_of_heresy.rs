// Generated from the card store by `just card header`: notes go below the end marker.
//! Glare of Heresy {1}{W}
//! Sorcery
//!
//! Exile target white permanent.
// End of the generated card header.
// Provisional (unread 3ac99607071c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlareOfHeresy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Colors(Colors::WHITE),
        ))
        .effect(&exile(target()))])
    .card();
