// Generated from the card store by `just card header`: notes go below the end marker.
//! Gluttonous Cyclops {5}{R}
//! Creature — Cyclops, 5/4
//!
//! {5}{R}{R}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and
//! it becomes monstrous.)
// End of the generated card header.
// Provisional (unread 7f8a81e8e8f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GluttonousCyclops
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{R}{R}"))).effect(&monstrosity(3))])
    .card();
