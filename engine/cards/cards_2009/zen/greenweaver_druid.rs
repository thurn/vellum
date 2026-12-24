// Generated from the card store by `just card header`: notes go below the end marker.
//! Greenweaver Druid {2}{G}
//! Creature — Elf Druid, 1/1
//!
//! {T}: Add {G}{G}.
// End of the generated card header.
// Provisional (unread 5a4bb1eae1e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreenweaverDruid
    .abilities(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 2))])
    .card();
