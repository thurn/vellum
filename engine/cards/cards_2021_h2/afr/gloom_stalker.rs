// Generated from the card store by `just card header`: notes go below the end marker.
//! Gloom Stalker {2}{W}
//! Creature — Dwarf Ranger, 2/3
//!
//! As long as you've completed a dungeon, this creature has double strike.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GloomStalker
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::CompletedDungeon(Players::You)),
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
