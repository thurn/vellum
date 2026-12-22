// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolf Pack {6}{G}{G}
//! Creature — Wolf, 7/6
//!
//! You may have this creature assign its combat damage as though it weren't blocked.
// End of the generated card header.
// Phase draft ca7f06040755: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WolfPack
    .abilities(&[Ability::rule_change(&assigns_combat_damage(
        Objects::This,
        Assigns::AsThoughUnblocked,
    ))])
    .card();
