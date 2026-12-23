// Generated from the card store by `just card header`: notes go below the end marker.
//! Conclave Cavalier {G}{G}{W}{W}
//! Creature — Centaur Knight, 4/4
//!
//! Vigilance
//! When this creature dies, create two 2/2 green and white Elf Knight creature tokens with
//! vigilance.
// End of the generated card header.
// Phase draft f9cc16b86ad4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Conclave Cavalier
static ELF_KNIGHT: CardDef = Token::ElfKnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::ConclaveCavalier
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &ELF_KNIGHT, 2))])
    .card()
    .creating(&[&ELF_KNIGHT]);
