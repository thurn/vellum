// Generated from the card store by `just card header`: notes go below the end marker.
//! Silkenfist Fighter {1}{W}
//! Creature — Kor Soldier, 1/3
//!
//! Whenever this creature becomes blocked, untap it.
// End of the generated card header.
// Provisional (unread 02e6a23ac482, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilkenfistFighter
    .abilities(&[Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&Effect::Untap(this()))])
    .card();
