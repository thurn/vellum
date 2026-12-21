// Generated from the card store by `just card header`: notes go below the end marker.
//! Symbiotic Beast {4}{G}{G}
//! Creature — Insect Beast, 4/4
//!
//! When this creature dies, create four 1/1 green Insect creature tokens.
// End of the generated card header.
// Phase draft 897db22a166b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Symbiotic Beast
static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::SymbioticBeast
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &INSECT, 4))])
    .card()
    .creating(&[&INSECT]);
