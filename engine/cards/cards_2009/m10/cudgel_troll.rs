// Generated from the card store by `just card header`: notes go below the end marker.
//! Cudgel Troll {2}{G}{G}
//! Creature — Troll, 4/3
//!
//! {G}: Regenerate this creature. (The next time this creature would be destroyed this turn,
//! instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Provisional (unread 1f069378be3e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CudgelTroll
    .abilities(&[Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this()))])
    .card();
