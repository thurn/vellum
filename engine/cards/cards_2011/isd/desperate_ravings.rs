// Generated from the card store by `just card header`: notes go below the end marker.
//! Desperate Ravings {1}{R}
//! Instant
//!
//! Draw two cards, then discard a card at random.
//! Flashback {2}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread d83a4bd43f90, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesperateRavings
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        discard_at_random(you(), Amount::Fixed(1)),
    ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{U}"),
        parts: &[],
    }])
    .card();
