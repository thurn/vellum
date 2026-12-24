// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Archaeologist {1}{U}
//! Creature — Human Wizard, 2/1
//!
//! {3}{U}{U}: Draw two cards.
// End of the generated card header.
// Provisional (unread 2ae71f81fb17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticArchaeologist
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{U}{U}"))).effect(&draw(you(), 2))])
    .card();
