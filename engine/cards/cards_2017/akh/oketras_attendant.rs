// Generated from the card store by `just card header`: notes go below the end marker.
//! Oketra's Attendant {3}{W}{W}
//! Creature — Bird Soldier, 3/3
//!
//! Flying
//! Cycling {2} ({2}, Discard this card: Draw a card.)
//! Embalm {3}{W}{W} ({3}{W}{W}, Exile this card from your graveyard: Create a token that's a copy
//! of it, except it's a white Zombie Bird Soldier with no mana cost. Embalm only as a sorcery.)
// End of the generated card header.
// Phase draft c717e8ebdbfe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OketrasAttendant
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::cycling(mana("{2}")),
        Ability::embalm(mana("{3}{W}{W}"), 0),
    ])
    .excepts(&[EMBALMED])
    .card();
