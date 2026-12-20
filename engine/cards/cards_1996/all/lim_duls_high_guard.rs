// Generated from the card store by `just card header`: notes go below the end marker.
//! Lim-Dûl's High Guard {1}{B}{B}
//! Creature — Skeleton, 2/1
//!
//! First strike
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Phase draft 3837326dbda9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LimDulsHighGuard
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this()))])
    .card();
