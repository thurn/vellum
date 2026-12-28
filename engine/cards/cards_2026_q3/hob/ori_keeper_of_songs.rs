// Generated from the card store by `just card header`: notes go below the end marker.
//! Ori, Keeper of Songs {2}{W}
//! Legendary Creature — Dwarf Bard, 3/3
//!
//! Storied (If you control three or more artifacts, legendaries, and/or Sagas, you have an enduring
//! story for the rest of the game.)
//! As long as you have an enduring story, Ori gets +1/+0 and has vigilance.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OriKeeperOfSongs
    .keywords(Keywords::STORIED)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Holds(
            you(),
            vellum_card::PlayerDesignation::EnduringStory,
        )),
        modifications: &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
    })])
    .card();
