// Generated from the card store by `just card header`: notes go below the end marker.
//! Lys Alana Huntmaster {2}{G}{G}
//! Creature — Elf Warrior, 3/3
//!
//! Whenever you cast an Elf spell, you may create a 1/1 green Elf Warrior creature token.
// End of the generated card header.
// Phase draft ebbd3f9a35af: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Lys Alana Huntmaster
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::LysAlanaHuntmaster
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Subtype(Subtype::Elf)))
            .effect(&may(you(), &create_tokens(you(), &ELF_WARRIOR, 1))),
    ])
    .card()
    .creating(&[&ELF_WARRIOR]);
