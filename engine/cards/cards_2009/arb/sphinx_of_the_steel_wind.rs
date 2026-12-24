// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx of the Steel Wind {5}{W}{U}{B}
//! Artifact Creature — Sphinx, 6/6
//!
//! Flying, first strike, vigilance, lifelink, protection from red and from green
// End of the generated card header.
// Provisional (unread 46ea75046409, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxOfTheSteelWind
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::FLYING)
            .union(Keywords::LIFELINK)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::RED.union(Colors::GREEN),
        ))],
    })])
    .card();
