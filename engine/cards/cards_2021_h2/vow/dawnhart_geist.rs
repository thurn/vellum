// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnhart Geist {1}{W}
//! Creature — Spirit Warlock, 1/3
//!
//! Whenever you cast an enchantment spell, you gain 2 life.
// End of the generated card header.
// Provisional (unread d0ad6efd657d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawnhartGeist
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .effect(&gain_life(you(), 2))])
    .card();
