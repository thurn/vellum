// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Duelist {W}
//! Creature — Kor Soldier, 1/1
//!
//! As long as this creature is equipped, it has double strike. (It deals both first-strike and
//! regular combat damage.)
// End of the generated card header.
// Provisional (unread d18c128619a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorDuelist
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(Objects::This, Filter::Equipped)),
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();
