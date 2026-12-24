// Generated from the card store by `just card header`: notes go below the end marker.
//! Leech Fanatic {1}{B}
//! Creature — Human Warlock, 2/2
//!
//! During your turn, this creature has lifelink.
// End of the generated card header.
// Provisional (unread 5eb994b19e9b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeechFanatic
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
    })])
    .card();
