// Generated from the card store by `just card header`: notes go below the end marker.
//! Fresh-Faced Recruit {1}{R/W}
//! Creature — Human Soldier, 2/1
//!
//! During your turn, this creature has first strike.
// End of the generated card header.
// Provisional (unread 25bd6f72c863, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreshFacedRecruit
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();
