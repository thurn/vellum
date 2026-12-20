// Generated from the card store by `just card header`: notes go below the end marker.
//! Dromad Purebred {4}{W}
//! Creature — Camel Beast, 1/5
//!
//! Whenever this creature is dealt damage, you gain 1 life.
// End of the generated card header.
// Phase draft c39b9d75473d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DromadPurebred
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&gain_life(you(), 1))])
    .card();
