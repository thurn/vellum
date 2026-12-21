// Generated from the card store by `just card header`: notes go below the end marker.
//! Selesnya Sentry {2}{W}
//! Creature — Elephant Soldier, 3/2
//!
//! {5}{G}: Regenerate this creature.
// End of the generated card header.
// Phase draft 721dca829a2f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelesnyaSentry
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{G}"))).effect(&regenerate(this()))])
    .card();
