// Generated from the card store by `just card header`: notes go below the end marker.
//! Outland Colossus {3}{G}{G}
//! Creature — Giant, 6/6
//!
//! Renown 6 (When this creature deals combat damage to a player, if it isn't renowned, put six
//! +1/+1 counters on it and it becomes renowned.)
//! This creature can't be blocked by more than one creature.
// End of the generated card header.
// Phase draft 5e5e73ef0090: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OutlandColossus
    .abilities(&[
        Ability::renown(6),
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtMost(1))),
    ])
    .card();
