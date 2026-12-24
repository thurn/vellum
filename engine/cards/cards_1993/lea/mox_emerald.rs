// Generated from the card store by `just card header`: notes go below the end marker.
//! Mox Emerald {0}
//! Artifact
//!
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread e57f64f650e6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoxEmerald
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
