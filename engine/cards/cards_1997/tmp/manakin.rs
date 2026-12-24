// Generated from the card store by `just card header`: notes go below the end marker.
//! Manakin {2}
//! Artifact Creature — Construct, 1/1
//!
//! {T}: Add {C}.
// End of the generated card header.
// Provisional (unread 0e281ff84c3c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Manakin
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])
    .card();
