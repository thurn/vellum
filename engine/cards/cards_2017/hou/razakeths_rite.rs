// Generated from the card store by `just card header`: notes go below the end marker.
//! Razaketh's Rite {3}{B}{B}
//! Sorcery
//!
//! Search your library for a card, put that card into your hand, then shuffle.
//! Cycling {B} ({B}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 36d1c2a23c6e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazakethsRite
    .abilities(&[
        Ability::spell().effect(&search(you(), Filter::Any, Found::ToHand)),
        Ability::cycling(mana("{B}")),
    ])
    .card();
