// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Speculation {U}
//! Sorcery
//!
//! Buyback {2} (You may pay an additional {2} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Scry 3. (Look at the top three cards of your library, then put any number of them on the bottom
//! and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread b7fe068d6196, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticSpeculation
    .abilities(&[Ability::spell().effect(&scry(you(), 3))])
    .casting(&[CastingOption::Buyback(mana("{2}"))])
    .card();
