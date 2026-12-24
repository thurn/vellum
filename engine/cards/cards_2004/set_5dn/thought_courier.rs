// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Courier {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread 503a23e93b50, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtCourier
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))
    ])
    .card();
