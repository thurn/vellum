// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Bazaar {1}{U}
//! Creature — Human Wizard, 0/1
//!
//! {T}: Draw two cards, then discard three cards.
// End of the generated card header.
// Provisional (unread 3383ce2aa034, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagusOfTheBazaar
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 2), discard(you(), 3)]))
    ])
    .card();
