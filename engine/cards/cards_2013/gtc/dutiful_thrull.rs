// Generated from the card store by `just card header`: notes go below the end marker.
//! Dutiful Thrull {W}
//! Creature — Thrull, 1/1
//!
//! {B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread e50bd7198949, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DutifulThrull
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
