// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldenglow Moth {W}
//! Creature — Insect, 0/1
//!
//! Flying
//! Whenever this creature blocks, you may gain 4 life.
// End of the generated card header.
// Phase draft 79831f5328d6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldenglowMoth
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&may(you(), &gain_life(you(), 4)))])
    .card();
