// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnassid {4}{G}{G}
//! Creature — Beast, 5/4
//!
//! Trample
//! {1}{G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 12185773fa8e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Carnassid
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this()))])
    .card();
