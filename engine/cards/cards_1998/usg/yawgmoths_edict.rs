// Generated from the card store by `just card header`: notes go below the end marker.
//! Yawgmoth's Edict {1}{B}
//! Enchantment
//!
//! Whenever an opponent casts a white spell, that player loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread ec7dd31dc31c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YawgmothsEdict
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Colors(Colors::WHITE),
    ))
    .effect(&sequence(&[
        lose_life(that_player(), 1),
        gain_life(you(), 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
