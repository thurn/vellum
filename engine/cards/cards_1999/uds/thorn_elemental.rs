// Generated from the card store by `just card header`: notes go below the end marker.
//! Thorn Elemental {5}{G}{G}
//! Creature — Elemental, 7/7
//!
//! You may have this creature assign its combat damage as though it weren't blocked.
// End of the generated card header.
// Provisional (unread 6387e667f963, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThornElemental
    .abilities(&[Ability::rule_change(&assigns_combat_damage(
        Objects::This,
        Assigns::AsThoughUnblocked,
    ))])
    .card();
