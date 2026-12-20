// Generated from the card store by `just card header`: notes go below the end marker.
//! Whispers of the Muse {U}
//! Instant
//!
//! Buyback {5} (You may pay an additional {5} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Draw a card.
// End of the generated card header.
// Phase draft e86cc7f655a3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhispersOfTheMuse
    .abilities(&[Ability::spell().effect(&draw(you(), 1))])
    .casting(&[CastingOption::Buyback(mana("{5}"))])
    .card();
