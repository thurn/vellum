// Generated from the card store by `just card header`: notes go below the end marker.
//! Draconic Muralists {3}{G}
//! Creature — Dragon Bard, 4/3
//!
//! When this creature dies, you may search your library for a Dragon card, reveal it, put it into
//! your hand, then shuffle.
// End of the generated card header.
// Phase draft 92f5fe943911: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DraconicMuralists
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&may(
        you(),
        &search(you(), Filter::Subtype(Subtype::Dragon), Found::RevealToHand),
    ))])
    .card();
