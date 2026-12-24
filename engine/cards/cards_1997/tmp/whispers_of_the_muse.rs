// Generated from the card store by `just card header`: notes go below the end marker.
//! Whispers of the Muse {U}
//! Instant
//!
//! Buyback {5} (You may pay an additional {5} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Draw a card.
// End of the generated card header.
// Provisional (unread e86cc7f655a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhispersOfTheMuse
    .abilities(&[Ability::spell().effect(&draw(you(), 1))])
    .casting(&[CastingOption::Buyback(mana("{5}"))])
    .card();
