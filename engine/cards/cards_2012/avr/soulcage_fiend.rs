// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulcage Fiend {1}{B}{B}
//! Creature — Demon, 3/2
//!
//! When this creature dies, each player loses 3 life.
// End of the generated card header.
// Provisional (unread 0aeae69dc952, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulcageFiend
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&lose_life(each_player(), 3))])
    .card();
