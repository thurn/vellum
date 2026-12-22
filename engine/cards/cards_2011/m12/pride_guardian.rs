// Generated from the card store by `just card header`: notes go below the end marker.
//! Pride Guardian {W}
//! Creature — Cat Monk, 0/3
//!
//! Defender
//! Whenever this creature blocks, you gain 3 life.
// End of the generated card header.
// Phase draft 61b5011bc863: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrideGuardian
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&gain_life(you(), 3))])
    .card();
