// Generated from the card store by `just card header`: notes go below the end marker.
//! Sisay's Ring {4}
//! Artifact
//!
//! {T}: Add {C}{C}.
// End of the generated card header.
// Provisional (unread 8a050a13e247, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SisaysRing
    .abilities(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2))])
    .card();
