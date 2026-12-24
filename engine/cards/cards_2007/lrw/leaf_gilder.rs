// Generated from the card store by `just card header`: notes go below the end marker.
//! Leaf Gilder {1}{G}
//! Creature — Elf Druid, 2/1
//!
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread d4ae7b97c7e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeafGilder
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
