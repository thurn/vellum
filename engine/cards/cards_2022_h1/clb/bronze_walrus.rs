// Generated from the card store by `just card header`: notes go below the end marker.
//! Bronze Walrus {3}
//! Artifact Creature — Walrus, 2/2
//!
//! When this creature enters, scry 2. (Look at the top two cards of your library, then put any
//! number of them on the bottom and the rest on top in any order.)
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread e081c37b1627, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BronzeWalrus
    .abilities(&[
        when_enters(&scry(you(), 2)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
