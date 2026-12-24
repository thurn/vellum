// Generated from the card store by `just card header`: notes go below the end marker.
//! Pewter Golem {5}
//! Artifact Creature — Golem, 4/2
//!
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread f70d90238e9a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PewterGolem
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this()))])
    .card();
