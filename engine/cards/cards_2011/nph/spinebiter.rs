// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinebiter {4}{G}{G}
//! Creature — Phyrexian Beast, 3/4
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! You may have this creature assign its combat damage as though it weren't blocked.
// End of the generated card header.
// Phase draft 97f9ad0ce76a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Spinebiter
    .keywords(Keywords::INFECT)
    .abilities(&[Ability::rule_change(&assigns_combat_damage(
        Objects::This,
        Assigns::AsThoughUnblocked,
    ))])
    .card();
