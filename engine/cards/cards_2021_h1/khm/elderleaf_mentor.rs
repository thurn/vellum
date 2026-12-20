// Generated from the card store by `just card header`: notes go below the end marker.
//! Elderleaf Mentor {3}{G}
//! Creature — Elf Warrior, 3/2
//!
//! When this creature enters, create a 1/1 green Elf Warrior creature token.
// End of the generated card header.
// Phase draft 651d3f116602: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Elderleaf Mentor
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::ElderleafMentor
    .abilities(&[when_enters(&create_tokens(you(), &ELF_WARRIOR, 1))])
    .card()
    .creating(&[&ELF_WARRIOR]);
