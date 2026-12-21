// Generated from the card store by `just card header`: notes go below the end marker.
//! Beamsaw Prospector {1}{B}
//! Creature — Human Artificer, 2/1
//!
//! When this creature dies, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: Search your library for a basic land card, put it onto the battlefield tapped, then
//! shuffle.")
// End of the generated card header.
// Phase draft d8a05cb8ec00: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::LANDER;

pub static CARD: CardDef = Printed::BeamsawProspector
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &LANDER, 1))])
    .card()
    .creating(&[&LANDER]);
