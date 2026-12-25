// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Scythemaster {2}{W}
//! Creature — Kor Soldier Ally, 3/1
//!
//! This creature has first strike as long as it's attacking.
// End of the generated card header.
// Provisional (unread cce315cbd988, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorScythemaster
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(this(), Filter::Attacking)),
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();
