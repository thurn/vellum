// Generated from the card store by `just card header`: notes go below the end marker.
//! Treasure Trove {2}{U}{U}
//! Enchantment
//!
//! {2}{U}{U}: Draw a card.
// End of the generated card header.
// Provisional (unread 5d84179d7fe3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreasureTrove
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{U}{U}"))).effect(&draw(you(), 1))])
    .card();
