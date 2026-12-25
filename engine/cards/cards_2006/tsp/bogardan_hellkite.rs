// Generated from the card store by `just card header`: notes go below the end marker.
//! Bogardan Hellkite {6}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flash
//! Flying
//! When this creature enters, it deals 5 damage divided as you choose among any number of targets.
// End of the generated card header.
// Provisional (unread 18e821a669f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogardanHellkite
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::any_target().range(0, 5))
        .effect(&deal_divided(5))])
    .card();
