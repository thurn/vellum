// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Fateshaper {6}{U}
//! Creature — Bird Wizard, 4/5
//!
//! Flying
//! When this creature enters, look at the top four cards of your library, then put them back in any
//! order.
//! {4}{U}: Look at the top four cards of your library, then put them back in any order.
// End of the generated card header.
// Provisional (unread 8020020b6b4c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenFateshaper
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&reorder_top(you(), 4)),
        Ability::activated(Cost::mana(mana("{4}{U}"))).effect(&reorder_top(you(), 4)),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Then]),
        Wording::of(1).joined(&[Join::Then]),
    ])
    .card();
