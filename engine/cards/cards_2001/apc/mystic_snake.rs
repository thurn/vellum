// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Snake {1}{G}{U}{U}
//! Creature — Snake, 2/2
//!
//! Flash
//! When this creature enters, counter target spell.
// End of the generated card header.
// Provisional (unread a7adb4c437c7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticSnake
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .card();
