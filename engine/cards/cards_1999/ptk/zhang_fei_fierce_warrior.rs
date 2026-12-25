// Generated from the card store by `just card header`: notes go below the end marker.
//! Zhang Fei, Fierce Warrior {4}{W}{W}
//! Legendary Creature — Human Soldier Warrior, 4/4
//!
//! Vigilance; horsemanship (This creature can't be blocked except by creatures with horsemanship.)
// End of the generated card header.
// Provisional (unread 76bfbbd9df9d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZhangFeiFierceWarrior
    .keywords(Keywords::HORSEMANSHIP.union(Keywords::VIGILANCE))
    .card();
