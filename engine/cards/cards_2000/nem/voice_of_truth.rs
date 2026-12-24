// Generated from the card store by `just card header`: notes go below the end marker.
//! Voice of Truth {3}{W}
//! Creature — Angel, 2/2
//!
//! Flying, protection from white
// End of the generated card header.
// Provisional (unread cc17fd003c6f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoiceOfTruth
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::WHITE,
        ))],
    })])
    .card();
