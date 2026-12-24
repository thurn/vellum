// Generated from the card store by `just card header`: notes go below the end marker.
//! Druid of the Anima {1}{G}
//! Creature — Elf Druid, 1/1
//!
//! {T}: Add {R}, {G}, or {W}.
// End of the generated card header.
// Provisional (unread 4ea79dea9d39, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DruidOfTheAnima
    .abilities(&[Ability::tap_for_mana(ManaSet {
        colors: 0b01_1001,
        amount: 1,
    })])
    .card();
