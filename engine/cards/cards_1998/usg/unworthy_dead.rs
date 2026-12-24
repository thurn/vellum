// Generated from the card store by `just card header`: notes go below the end marker.
//! Unworthy Dead {1}{B}
//! Creature — Phyrexian Skeleton, 1/1
//!
//! {B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 86fee13fe731, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnworthyDead
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
