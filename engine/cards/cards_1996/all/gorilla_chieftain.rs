// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorilla Chieftain {2}{G}{G}
//! Creature — Ape, 3/3
//!
//! {1}{G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 9c713416a1b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorillaChieftain
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this()))])
    .card();
