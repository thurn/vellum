// Generated from the card store by `just card header`: notes go below the end marker.
//! Bogardan Lancer {1}{R}
//! Creature — Human Knight, 1/1
//!
//! Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1
//! counter on it.)
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
// End of the generated card header.
// Provisional (unread 65071202dffb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogardanLancer
    .keywords(Keywords::FLANKING)
    .abilities(&[Ability::bloodthirst(1), Ability::flanking()])
    .card();
