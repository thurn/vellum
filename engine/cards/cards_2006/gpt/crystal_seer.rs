// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystal Seer {4}{U}
//! Creature — Vedalken Wizard, 2/2
//!
//! When this creature enters, look at the top four cards of your library, then put them back in any
//! order.
//! {4}{U}: Return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 4c814e27798f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystalSeer
    .abilities(&[
        when_enters(&reorder_top(you(), 4)).joined(&[vellum_card::Join::Then]),
        Ability::activated(Cost::mana(mana("{4}{U}"))).effect(&return_to_hand(this())),
    ])
    .card();
