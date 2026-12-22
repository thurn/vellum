// Generated from the card store by `just card header`: notes go below the end marker.
//! Simic Ragworm {3}{G}
//! Creature — Worm, 3/3
//!
//! {U}: Untap this creature.
// End of the generated card header.
// Phase draft 672c11171af9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimicRagworm
    .abilities(&[Ability::activated(Cost::mana(mana("{U}"))).effect(&Effect::Untap(this()))])
    .card();
