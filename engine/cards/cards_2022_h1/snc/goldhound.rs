// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldhound {R}
//! Artifact Creature — Treasure Dog, 1/1
//!
//! First strike
//! Menace (This creature can't be blocked except by two or more creatures.)
//! {T}, Sacrifice this creature: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 618cd45d5478, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Goldhound
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::MENACE))
    .abilities(&[Ability::mana(tap_and_sacrifice(), ManaSet::any_color(1))])
    .card();
