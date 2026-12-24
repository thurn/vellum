// Generated from the card store by `just card header`: notes go below the end marker.
//! Otherworldly Gaze {U}
//! Instant
//!
//! Surveil 3. (Look at the top three cards of your library, then put any number of them into your
//! graveyard and the rest on top of your library in any order.)
//! Flashback {1}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 02eea508c3fb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OtherworldlyGaze
    .abilities(&[Ability::spell().effect(&surveil(you(), 3))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{U}"),
        parts: &[],
    }])
    .card();
