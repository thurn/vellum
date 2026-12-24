// Generated from the card store by `just card header`: notes go below the end marker.
//! Warmth {1}{W}
//! Enchantment
//!
//! Whenever an opponent casts a red spell, you gain 2 life.
// End of the generated card header.
// Provisional (unread 0337a0332df2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Warmth
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Colors(Colors::RED),
    ))
    .effect(&gain_life(you(), 2))])
    .card();
