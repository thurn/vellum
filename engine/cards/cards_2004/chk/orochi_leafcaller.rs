// Generated from the card store by `just card header`: notes go below the end marker.
//! Orochi Leafcaller {G}
//! Creature — Snake Shaman, 1/1
//!
//! {G}: Add one mana of any color.
// End of the generated card header.
// Phase draft 4c29ca8d8d07: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrochiLeafcaller
    .abilities(&[Ability::mana(
        Cost::mana(mana("{G}")),
        ManaSet::any_color(1),
    )])
    .card();
