// Generated from the card store by `just card header`: notes go below the end marker.
//! Sliptide Serpent {4}{U}{U}
//! Creature — Serpent, 4/4
//!
//! {3}{U}: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 8c80d7321f74, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SliptideSerpent
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&return_to_hand(this()))])
    .card();
