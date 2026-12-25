// Generated from the card store by `just card header`: notes go below the end marker.
//! Soltari Lancer {2}{W}
//! Creature — Soltari Knight, 2/2
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! This creature has first strike as long as it's attacking.
// End of the generated card header.
// Provisional (unread d9da5f3b288e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoltariLancer
    .keywords(Keywords::SHADOW)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(this(), Filter::Attacking)),
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();
