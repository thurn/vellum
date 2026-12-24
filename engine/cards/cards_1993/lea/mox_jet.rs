// Generated from the card store by `just card header`: notes go below the end marker.
//! Mox Jet {0}
//! Artifact
//!
//! {T}: Add {B}.
// End of the generated card header.
// Provisional (unread aab3f8bd936a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoxJet
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))])
    .card();
