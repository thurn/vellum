// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathcoil Wurm {6}{G}{G}
//! Creature — Wurm, 7/6
//!
//! You may have this creature assign its combat damage as though it weren't blocked.
// End of the generated card header.
// Provisional (unread f65761789732, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathcoilWurm
    .abilities(&[Ability::rule_change(&assigns_combat_damage(
        Objects::This,
        Assigns::AsThoughUnblocked,
    ))])
    .card();
