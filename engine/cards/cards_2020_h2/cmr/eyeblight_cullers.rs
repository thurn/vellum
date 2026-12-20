// Generated from the card store by `just card header`: notes go below the end marker.
//! Eyeblight Cullers {4}{B}
//! Creature — Elf Warrior, 3/3
//!
//! When this creature dies, create three 1/1 green Elf Warrior creature tokens, then mill three
//! cards. (Put the top three cards of your library into your graveyard.)
// End of the generated card header.
// Phase draft d93e33322275: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Eyeblight Cullers
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::EyeblightCullers
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        create_tokens(you(), &ELF_WARRIOR, 3),
        mill(you(), 3),
    ]))])
    .card()
    .creating(&[&ELF_WARRIOR]);
