// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Roustabout {1}{B}
//! Creature — Skeleton Warrior, 1/1
//!
//! Unleash (You may have this creature enter with a +1/+1 counter on it. It can't block as long as
//! it has a +1/+1 counter on it.)
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Phase draft f8d10b8ab4d3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimRoustabout
    .abilities(&[
        Ability::UNLEASH[0],
        Ability::UNLEASH[1],
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this())),
    ])
    .card();
