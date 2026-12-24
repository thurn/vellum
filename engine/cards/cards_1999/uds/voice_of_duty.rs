// Generated from the card store by `just card header`: notes go below the end marker.
//! Voice of Duty {3}{W}
//! Creature — Angel, 2/2
//!
//! Flying, protection from green
// End of the generated card header.
// Provisional (unread 67547174f9b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoiceOfDuty
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::GREEN,
        ))],
    })])
    .card();
