// Generated from the card store by `just card header`: notes go below the end marker.
//! Mox Sapphire {0}
//! Artifact
//!
//! {T}: Add {U}.
// End of the generated card header.
// Provisional (unread 275782877252, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoxSapphire
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))])
    .card();
