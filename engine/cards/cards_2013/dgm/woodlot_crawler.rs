// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodlot Crawler {U}{B}
//! Creature — Insect, 2/1
//!
//! Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
//! Protection from green
// End of the generated card header.
// Provisional (unread f9ecb11f465e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodlotCrawler
    .keywords(Keywords::FORESTWALK)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::GREEN,
        ))],
    })])
    .card();
