// Generated from the card store by `just card header`: notes go below the end marker.
//! Elite Guardmage {2}{W}{U}
//! Creature — Human Wizard, 2/3
//!
//! Flying
//! When this creature enters, you gain 3 life and draw a card.
// End of the generated card header.
// Provisional (unread 7d366f8b6cb2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EliteGuardmage
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        gain_life(you(), 3),
        draw(you(), 1),
    ]))])
    .card();
