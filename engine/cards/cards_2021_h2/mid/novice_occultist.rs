// Generated from the card store by `just card header`: notes go below the end marker.
//! Novice Occultist {1}{B}
//! Creature — Human Wizard, 1/2
//!
//! When this creature dies, you draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (unread 4bb2bd4845c9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoviceOccultist
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
