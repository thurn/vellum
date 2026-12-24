// Generated from the card store by `just card header`: notes go below the end marker.
//! Third Path Savant {2}{U}
//! Creature — Human Wizard, 2/3
//!
//! {7}: Draw two cards.
// End of the generated card header.
// Provisional (unread 1cbf6a3cc7b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThirdPathSavant
    .abilities(&[Ability::activated(Cost::mana(mana("{7}"))).effect(&draw(you(), 2))])
    .card();
