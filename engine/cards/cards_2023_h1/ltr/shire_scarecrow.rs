// Generated from the card store by `just card header`: notes go below the end marker.
//! Shire Scarecrow {2}
//! Artifact Creature — Scarecrow, 0/3
//!
//! Defender
//! {1}: Add one mana of any color. Activate only once each turn.
// End of the generated card header.
// Provisional (unread 1326e60b2425, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShireScarecrow
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::mana(Cost::mana(mana("{1}")), ManaSet::any_color(1)).once_each_turn()])
    .card();
