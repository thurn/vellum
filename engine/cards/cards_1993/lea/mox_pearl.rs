// Generated from the card store by `just card header`: notes go below the end marker.
//! Mox Pearl {0}
//! Artifact
//!
//! {T}: Add {W}.
// End of the generated card header.
// Provisional (unread 12782d6aeec6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoxPearl
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))])
    .card();
