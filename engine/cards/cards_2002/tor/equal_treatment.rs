// Generated from the card store by `just card header`: notes go below the end marker.
//! Equal Treatment {1}{W}
//! Instant
//!
//! If any source would deal 1 or more damage to a permanent or player this turn, it deals 2 damage
//! to that permanent or player instead.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EqualTreatment
    .abilities(&[Ability::spell().effect(&sequence(&[set_all_damage(2), draw(you(), 1)]))])
    .card();
