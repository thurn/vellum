// Generated from the card store by `just card header`: notes go below the end marker.
//! Pride Guardian {W}
//! Creature — Cat Monk, 0/3
//!
//! Defender
//! Whenever this creature blocks, you gain 3 life.
// End of the generated card header.
// Provisional (unread 61b5011bc863, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrideGuardian
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&Trigger::BLOCKS).effect(&gain_life(you(), 3))])
    .card();
