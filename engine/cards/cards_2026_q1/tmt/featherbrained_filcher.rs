// Generated from the card store by `just card header`: notes go below the end marker.
//! Featherbrained Filcher {W}
//! Creature — Bird Mutant, 0/2
//!
//! Flying
//! When this creature leaves the battlefield, create a Food token. (It's an artifact with "{2},
//! {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Phase draft b8e9cf43b131: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::FeatherbrainedFilcher
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::LEAVES).effect(&create_tokens(you(), &FOOD, 1))])
    .card()
    .creating(&[&FOOD]);
