// Generated from the card store by `just card header`: notes go below the end marker.
//! Inexorable Tide {3}{U}{U}
//! Enchantment
//!
//! Whenever you cast a spell, proliferate. (Choose any number of permanents and/or players, then
//! give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread d295e0c3eefa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InexorableTide
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&Effect::Proliferate),
    ])
    .card();
