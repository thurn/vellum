// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Snake {1}{G}{U}{U}
//! Creature — Snake, 2/2
//!
//! Flash
//! When this creature enters, counter target spell.
// End of the generated card header.
// Phase draft a7adb4c437c7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticSnake
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .card();
