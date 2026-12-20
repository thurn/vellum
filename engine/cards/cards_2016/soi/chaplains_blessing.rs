// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaplain's Blessing {W}
//! Sorcery
//!
//! You gain 5 life.
// End of the generated card header.
// Phase draft 0d08ab85545a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChaplainsBlessing
    .abilities(&[Ability::spell().effect(&gain_life(you(), 5))])
    .card();
