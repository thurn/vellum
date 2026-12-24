// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormchaser Mage {U}{R}
//! Creature — Human Wizard, 1/3
//!
//! Flying, haste
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread 18482ee9bc92, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormchaserMage
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::prowess()])
    .card();
