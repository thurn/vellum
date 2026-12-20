// Generated from the card store by `just card header`: notes go below the end marker.
//! Elturgard Ranger {4}{G}
//! Creature — Human Elf Ranger, 4/1
//!
//! Reach
//! When this creature enters, create a 2/2 green Wolf creature token.
// End of the generated card header.
// Phase draft a9ab5ff4fbf3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Elturgard Ranger
static WOLF: CardDef = Token::WolfTokenG.card();

pub static CARD: CardDef = Printed::ElturgardRanger
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&create_tokens(you(), &WOLF, 1))])
    .card()
    .creating(&[&WOLF]);
