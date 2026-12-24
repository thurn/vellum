// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismite {2}
//! Artifact Creature — Golem, 2/1
//!
//! {2}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread a130ab3da1b7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Prismite
    .abilities(&[Ability::mana(
        Cost::mana(mana("{2}")),
        ManaSet::any_color(1),
    )])
    .card();
