// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Archmage {2}{U}{U}
//! Creature — Vedalken Wizard, 0/2
//!
//! Whenever you cast an artifact spell, draw a card.
// End of the generated card header.
// Phase draft 237e7531fb08: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenArchmage
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ARTIFACT),
    ))
    .effect(&draw(you(), 1))])
    .card();
