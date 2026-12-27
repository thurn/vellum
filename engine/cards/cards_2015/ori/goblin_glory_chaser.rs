// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Glory Chaser {R}
//! Creature — Goblin Warrior, 1/1
//!
//! Renown 1 (When this creature deals combat damage to a player, if it isn't renowned, put a +1/+1
//! counter on it and it becomes renowned.)
//! As long as this creature is renowned, it has menace. (It can't be blocked except by two or more
//! creatures.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinGloryChaser
    .abilities(&[
        Ability::renown(1),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(Condition::Renowned(this())),
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
    ])
    .card();
