// Generated from the card store by `just card header`: notes go below the end marker.
//! Chill of Foreboding {2}{U}
//! Sorcery
//!
//! Each player mills five cards.
//! Flashback {7}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 6733bf443f6f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChillOfForeboding
    .abilities(&[Ability::spell().effect(&mill(each_player(), 5))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{7}{U}"),
        parts: &[],
    }])
    .card();
