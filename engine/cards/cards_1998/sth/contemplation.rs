// Generated from the card store by `just card header`: notes go below the end marker.
//! Contemplation {1}{W}{W}
//! Enchantment
//!
//! Whenever you cast a spell, you gain 1 life.
// End of the generated card header.
// Provisional (unread cb3872031ec8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Contemplation
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&gain_life(you(), 1)),
    ])
    .card();
