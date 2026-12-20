// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Initiate {3}{U}
//! Creature — Bird Warrior, 3/2
//!
//! Flying
//! Embalm {6}{U} ({6}{U}, Exile this card from your graveyard: Create a token that's a copy of it,
//! except it's a white Zombie Bird Warrior with no mana cost. Embalm only as a sorcery.)
// End of the generated card header.
// Phase draft efc59871fb46: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenInitiate
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::embalm(mana("{6}{U}"), 0)])
    .excepts(&[EMBALMED])
    .card();
