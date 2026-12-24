// Generated from the card store by `just card header`: notes go below the end marker.
//! Regenerate {1}{G}
//! Instant
//!
//! Regenerate target creature. (The next time that creature would be destroyed this turn, instead
//! tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Provisional (unread 039fe5c0f23b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Regenerate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&regenerate(target()))])
    .card();
