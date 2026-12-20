// Generated from the card store by `just card header`: notes go below the end marker.
//! Ithilien Kingfisher {2}{U}
//! Creature — Bird, 2/1
//!
//! Flying
//! When this creature dies, draw a card.
// End of the generated card header.
// Phase draft 2e8e5f8a822f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IthilienKingfisher
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
