// Generated from the card store by `just card header`: notes go below the end marker.
//! Clay Statue {4}
//! Artifact Creature — Golem, 3/1
//!
//! {2}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 25b83a6d7e7d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClayStatue
    .abilities(&[Ability::activated(Cost::mana(mana("{2}"))).effect(&regenerate(this()))])
    .card();
