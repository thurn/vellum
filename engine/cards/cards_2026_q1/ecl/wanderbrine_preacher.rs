// Generated from the card store by `just card header`: notes go below the end marker.
//! Wanderbrine Preacher {1}{W}
//! Creature — Merfolk Cleric, 2/2
//!
//! Whenever this creature becomes tapped, you gain 2 life.
// End of the generated card header.
// Provisional (unread c48c47e7e93e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderbrinePreacher
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&gain_life(you(), 2))])
    .card();
