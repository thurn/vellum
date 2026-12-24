// Generated from the card store by `just card header`: notes go below the end marker.
//! Druid of the Cowl {1}{G}
//! Creature — Elf Druid, 1/3
//!
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (unread 4618e37676c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DruidOfTheCowl
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
