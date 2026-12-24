// Generated from the card store by `just card header`: notes go below the end marker.
//! Faithless Looting {R}
//! Sorcery
//!
//! Draw two cards, then discard two cards.
//! Flashback {2}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 3e39a0966d97, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaithlessLooting
    .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 2), discard(you(), 2)]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{R}"),
        parts: &[],
    }])
    .card();
