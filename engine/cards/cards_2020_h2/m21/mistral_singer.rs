// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistral Singer {2}{U}
//! Creature — Siren, 2/2
//!
//! Flying
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Phase draft 80fc838ba4f8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistralSinger
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::prowess()])
    .card();
