// Generated from the card store by `just card header`: notes go below the end marker.
//! Symbiote Spawn {2}{B}
//! Creature — Symbiote Villain, 3/2
//!
//! When this creature dies, each opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (unread 1c7bdc8b1575, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SymbioteSpawn
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        lose_life(each_opponent(), 2),
        gain_life(you(), 2),
    ]))])
    .card();
