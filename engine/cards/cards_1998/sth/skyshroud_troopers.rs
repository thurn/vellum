// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud Troopers {3}{G}
//! Creature — Elf Druid Warrior, 3/3
//!
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread 5ac13d6e6959, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshroudTroopers
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
