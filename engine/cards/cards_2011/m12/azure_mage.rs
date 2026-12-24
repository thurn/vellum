// Generated from the card store by `just card header`: notes go below the end marker.
//! Azure Mage {1}{U}
//! Creature — Human Wizard, 2/1
//!
//! {3}{U}: Draw a card.
// End of the generated card header.
// Provisional (unread 32aeeb9ba837, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AzureMage
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&draw(you(), 1))])
    .card();
