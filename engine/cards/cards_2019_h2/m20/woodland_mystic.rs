// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodland Mystic {1}{G}
//! Creature — Elf Druid, 1/1
//!
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread 79d63dbe8d54, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodlandMystic
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
