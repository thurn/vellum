// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud Troll {2}{G}{G}
//! Creature — Troll Giant, 3/3
//!
//! {1}{G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread e6edfbfab46d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshroudTroll
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this()))])
    .card();
