// Generated from the card store by `just card header`: notes go below the end marker.
//! Pride of Lions {3}{G}{G}
//! Creature — Cat, 4/4
//!
//! You may have this creature assign its combat damage as though it weren't blocked.
// End of the generated card header.
// Provisional (unread 1f25d417bb6f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrideOfLions
    .abilities(&[Ability::rule_change(&assigns_combat_damage(
        Objects::This,
        Assigns::AsThoughUnblocked,
    ))])
    .card();
