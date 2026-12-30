// Generated from the card store by `just card header`: notes go below the end marker.
//! Omen {1}{U}
//! Sorcery
//!
//! Look at the top three cards of your library, then put them back in any order. You may shuffle.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Omen
    .abilities(&[Ability::spell().effect(&sequence(&[
        sequence(&[reorder_top(you(), 3), may(you(), &shuffle(you()))]),
        draw(you(), 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Stop])])
    .card();
