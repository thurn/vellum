// Generated from the card store by `just card header`: notes go below the end marker.
//! Symbiotic Elf {3}{G}
//! Creature — Elf, 2/2
//!
//! When this creature dies, create two 1/1 green Insect creature tokens.
// End of the generated card header.
// Provisional (unread 4fae8a1a3631, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Symbiotic Elf
static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::SymbioticElf
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &INSECT, 2))])
    .card()
    .creating(&[&INSECT]);
