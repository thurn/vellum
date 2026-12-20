// Generated from the card store by `just card header`: notes go below the end marker.
//! Quill-Slinger Boggart {3}{B}
//! Creature — Goblin Warrior, 3/2
//!
//! Whenever a player casts a Kithkin spell, you may have target player lose 1 life.
// End of the generated card header.
// Phase draft dc4e66e7064e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuillSlingerBoggart
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Subtype(Subtype::Kithkin),
    ))
    .target(&TargetSpec::player())
    .effect(&may(you(), &lose_life(target_player(), 1)))])
    .card();
