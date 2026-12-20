// Generated from the card store by `just card header`: notes go below the end marker.
//! Innocuous Rat {1}{B}
//! Creature — Rat, 1/1
//!
//! When this creature dies, manifest dread. (Look at the top two cards of your library. Put one
//! onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face
//! up any time for its mana cost if it's a creature card.)
// End of the generated card header.
// Phase draft 5924d497e81d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InnocuousRat
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&manifest_dread(you()))])
    .card();
