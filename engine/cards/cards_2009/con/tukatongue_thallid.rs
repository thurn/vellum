// Generated from the card store by `just card header`: notes go below the end marker.
//! Tukatongue Thallid {G}
//! Creature — Fungus, 1/1
//!
//! When this creature dies, create a 1/1 green Saproling creature token.
// End of the generated card header.
// Phase draft 2e64fc4149b7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Tukatongue Thallid
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::TukatongueThallid
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &SAPROLING, 1))])
    .card()
    .creating(&[&SAPROLING]);
