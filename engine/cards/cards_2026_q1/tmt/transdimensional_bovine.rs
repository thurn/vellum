// Generated from the card store by `just card header`: notes go below the end marker.
//! Transdimensional Bovine {2}{G}
//! Creature — Ox Avatar, 0/4
//!
//! Flying
//! {T}: Add two mana of any one color.
// End of the generated card header.
// Provisional (unread 22f26a885fd9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TransdimensionalBovine
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(2))])
    .card();
