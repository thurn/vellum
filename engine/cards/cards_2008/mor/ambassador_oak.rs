// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambassador Oak {3}{G}
//! Creature — Treefolk Warrior, 3/3
//!
//! When this creature enters, create a 1/1 green Elf Warrior creature token.
// End of the generated card header.
// Phase draft 3c7ab19c18db: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Ambassador Oak
static ELF_WARRIOR: CardDef = Token::ElfWarriorTokenG.card();

pub static CARD: CardDef = Printed::AmbassadorOak
    .abilities(&[when_enters(&create_tokens(you(), &ELF_WARRIOR, 1))])
    .card()
    .creating(&[&ELF_WARRIOR]);
