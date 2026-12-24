// Generated from the card store by `just card header`: notes go below the end marker.
//! Golden Hind {1}{G}
//! Creature — Elk, 2/1
//!
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread ed5b7dd2b4e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldenHind
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
