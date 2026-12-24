// Generated from the card store by `just card header`: notes go below the end marker.
//! Voice of Grace {3}{W}
//! Creature — Angel, 2/2
//!
//! Flying, protection from black
// End of the generated card header.
// Provisional (unread bd03eeb2e173, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoiceOfGrace
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK,
        ))],
    })])
    .card();
