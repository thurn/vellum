// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarecrow Guide {2}
//! Artifact Creature — Scarecrow, 2/1
//!
//! Reach
//! {1}: Add one mana of any color. Activate only once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScarecrowGuide
    .keywords(Keywords::REACH)
    .abilities(&[Ability::mana(Cost::mana(mana("{1}")), ManaSet::any_color(1)).once_each_turn()])
    .card();
