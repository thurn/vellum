// Generated from the card store by `just card header`: notes go below the end marker.
//! Kuro's Taken {1}{B}
//! Creature — Rat Samurai, 1/1
//!
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Phase draft 7e59238483fc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KurosTaken
    .abilities(&[
        Ability::bushido(1),
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this())),
    ])
    .card();
