// Generated from the card store by `just card header`: notes go below the end marker.
//! Contemplation {1}{W}{W}
//! Enchantment
//!
//! Whenever you cast a spell, you gain 1 life.
// End of the generated card header.
// Phase draft cb3872031ec8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Contemplation
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&gain_life(you(), 1)),
    ])
    .card();
