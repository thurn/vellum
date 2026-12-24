// Generated from the card store by `just card header`: notes go below the end marker.
//! Boreal Druid {G}
//! Snow Creature — Elf Druid, 1/1
//!
//! {T}: Add {C}.
// End of the generated card header.
// Provisional (unread 342c40a5718d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorealDruid
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])
    .card();
