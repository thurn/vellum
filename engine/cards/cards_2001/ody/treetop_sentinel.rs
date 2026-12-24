// Generated from the card store by `just card header`: notes go below the end marker.
//! Treetop Sentinel {2}{U}{U}
//! Creature — Bird Soldier, 2/3
//!
//! Flying, protection from green
// End of the generated card header.
// Provisional (unread 052dbaa47cff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreetopSentinel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::GREEN,
        ))],
    })])
    .card();
