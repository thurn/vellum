// Generated from the card store by `just card header`: notes go below the end marker.
//! Horned Troll {2}{G}
//! Creature — Troll, 2/2
//!
//! {G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 9301773ee9fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HornedTroll
    .abilities(&[Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this()))])
    .card();
