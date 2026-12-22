// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Duelist {W}
//! Creature — Kor Soldier, 1/1
//!
//! As long as this creature is equipped, it has double strike. (It deals both first-strike and
//! regular combat damage.)
// End of the generated card header.
// Phase draft d18c128619a6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorDuelist
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(Objects::This, Filter::Equipped)),
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
