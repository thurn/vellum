// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinderbones {2}{B}
//! Creature — Elemental Skeleton, 1/1
//!
//! Wither (This deals damage to creatures in the form of -1/-1 counters.)
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread aaa220294601, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cinderbones
    .keywords(Keywords::WITHER)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this()))])
    .card();
