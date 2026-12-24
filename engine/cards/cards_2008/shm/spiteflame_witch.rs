// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiteflame Witch {1}{B/R}
//! Creature — Elemental Shaman, 2/1
//!
//! {B}{R}: Each player loses 1 life.
// End of the generated card header.
// Provisional (unread ad5cad63b978, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiteflameWitch
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}{R}"))).effect(&lose_life(each_player(), 1))
    ])
    .card();
