// Generated from the card store by `just card header`: notes go below the end marker.
//! About Face {R}
//! Instant
//!
//! Switch target creature's power and toughness until end of turn.
// End of the generated card header.
// Provisional (unread f11d89360459, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AboutFace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::SwitchPt],
            Duration::EndOfTurn,
        ))])
    .card();
