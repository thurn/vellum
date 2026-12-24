// Generated from the card store by `just card header`: notes go below the end marker.
//! Manor Skeleton {1}{B}
//! Creature — Skeleton, 1/1
//!
//! Haste
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 3ae9908ec71e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManorSkeleton
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this()))])
    .card();
