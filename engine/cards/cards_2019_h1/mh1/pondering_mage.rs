// Generated from the card store by `just card header`: notes go below the end marker.
//! Pondering Mage {3}{U}{U}
//! Creature — Human Wizard, 3/4
//!
//! When this creature enters, look at the top three cards of your library, then put them back in
//! any order. You may shuffle. Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PonderingMage
    .abilities(&[when_enters(&sequence(&[
        sequence(&[reorder_top(you(), 3), may(you(), &shuffle(you()))]),
        draw(you(), 1),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::Stop, Join::Stop])
        .refers(&[(1, Reference::It)])])
    .card();
