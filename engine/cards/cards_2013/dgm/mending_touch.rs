// Generated from the card store by `just card header`: notes go below the end marker.
//! Mending Touch {G}
//! Instant
//!
//! Regenerate target creature.
// End of the generated card header.
// Provisional (unread fa2b9065e143, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MendingTouch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&regenerate(target()))])
    .card();
