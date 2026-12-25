// Generated from the card store by `just card header`: notes go below the end marker.
//! Crew Captain {B}{R}{G}
//! Creature — Human Warrior, 4/2
//!
//! Haste
//! This creature has indestructible as long as it entered this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrewCaptain
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::EnteredThisTurn(Objects::This)),
        modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
    })])
    .card();
