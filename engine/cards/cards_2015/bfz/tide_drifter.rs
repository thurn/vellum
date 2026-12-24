// Generated from the card store by `just card header`: notes go below the end marker.
//! Tide Drifter {1}{U}
//! Creature — Eldrazi Drone, 0/5
//!
//! Devoid (This card has no color.)
//! Other colorless creatures you control get +0/+1.
// End of the generated card header.
// Provisional (unread a6018a8a54ab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TideDrifter
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colorless,
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 1)],
    })])
    .card();
