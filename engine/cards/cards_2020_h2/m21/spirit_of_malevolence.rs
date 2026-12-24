// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit of Malevolence {1}{B}
//! Creature — Spirit, 2/1
//!
//! When this creature dies, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread 93f3137ed285, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritOfMalevolence
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        lose_life(each_opponent(), 1),
        gain_life(you(), 1),
    ]))])
    .card();
