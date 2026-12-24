// Generated from the card store by `just card header`: notes go below the end marker.
//! Saltblast {3}{W}{W}
//! Sorcery
//!
//! Destroy target nonwhite permanent.
// End of the generated card header.
// Provisional (unread cc10f4d64a2c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Saltblast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Colors(Colors::WHITE)),
        ))
        .effect(&destroy(target()))])
    .card();
