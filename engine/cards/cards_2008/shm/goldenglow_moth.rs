// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldenglow Moth {W}
//! Creature — Insect, 0/1
//!
//! Flying
//! Whenever this creature blocks, you may gain 4 life.
// End of the generated card header.
// Provisional (unread 79831f5328d6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldenglowMoth
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&may(you(), &gain_life(you(), 4)))])
    .card();
