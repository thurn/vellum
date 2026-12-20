// Generated from the card store by `just card header`: notes go below the end marker.
//! Penumbra Bobcat {2}{G}
//! Creature — Cat, 2/1
//!
//! When this creature dies, create a 2/1 black Cat creature token.
// End of the generated card header.
// Phase draft f1f28a2f1362: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Penumbra Bobcat
static CAT: CardDef = Token::CatToken.card();

pub static CARD: CardDef = Printed::PenumbraBobcat
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &CAT, 1))])
    .card()
    .creating(&[&CAT]);
