// Generated from the card store by `just card header`: notes go below the end marker.
//! Silkenfist Order {3}{W}{W}
//! Creature — Kor Soldier, 3/5
//!
//! Whenever this creature becomes blocked, untap it.
// End of the generated card header.
// Provisional (unread 4a919b1c5b6d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilkenfistOrder
    .abilities(&[Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&Effect::Untap(this()))])
    .card();
