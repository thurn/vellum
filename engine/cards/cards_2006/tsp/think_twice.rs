// Generated from the card store by `just card header`: notes go below the end marker.
//! Think Twice {1}{U}
//! Instant
//!
//! Draw a card.
//! Flashback {2}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread fb903d9b7384, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThinkTwice
    .abilities(&[Ability::spell().effect(&draw(you(), 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{U}"),
        parts: &[],
    }])
    .card();
