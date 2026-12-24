// Generated from the card store by `just card header`: notes go below the end marker.
//! Chill of Foreboding {2}{U}
//! Sorcery
//!
//! Each player mills five cards.
//! Flashback {7}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft 6733bf443f6f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChillOfForeboding
    .abilities(&[Ability::spell().effect(&mill(each_player(), 5))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{7}{U}"),
        parts: &[],
    }])
    .card();
