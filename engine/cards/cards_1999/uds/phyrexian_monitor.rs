// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Monitor {3}{B}
//! Creature — Phyrexian Skeleton, 2/2
//!
//! {B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread ebb59ae90326, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianMonitor
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
