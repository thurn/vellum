// Generated from the card store by `just card header`: notes go below the end marker.
//! Words of Wisdom {1}{U}
//! Instant
//!
//! You draw two cards, then each other player draws a card.
// End of the generated card header.
// Provisional (unread 21806df5986f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WordsOfWisdom
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        draw(Players::EachOther(&Players::You), 1),
    ]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::Then])])
    .card();
