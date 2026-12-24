// Generated from the card store by `just card header`: notes go below the end marker.
//! Orochi Leafcaller {G}
//! Creature — Snake Shaman, 1/1
//!
//! {G}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 4c29ca8d8d07, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrochiLeafcaller
    .abilities(&[Ability::mana(
        Cost::mana(mana("{G}")),
        ManaSet::any_color(1),
    )])
    .card();
