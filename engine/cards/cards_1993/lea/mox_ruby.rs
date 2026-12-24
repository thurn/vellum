// Generated from the card store by `just card header`: notes go below the end marker.
//! Mox Ruby {0}
//! Artifact
//!
//! {T}: Add {R}.
// End of the generated card header.
// Provisional (unread 895e853dc31d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoxRuby
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))])
    .card();
