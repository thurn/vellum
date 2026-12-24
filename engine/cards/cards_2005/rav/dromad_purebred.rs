// Generated from the card store by `just card header`: notes go below the end marker.
//! Dromad Purebred {4}{W}
//! Creature — Camel Beast, 1/5
//!
//! Whenever this creature is dealt damage, you gain 1 life.
// End of the generated card header.
// Provisional (unread c39b9d75473d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DromadPurebred
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&gain_life(you(), 1))])
    .card();
