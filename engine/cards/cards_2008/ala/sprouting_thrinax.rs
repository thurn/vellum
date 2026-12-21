// Generated from the card store by `just card header`: notes go below the end marker.
//! Sprouting Thrinax {B}{R}{G}
//! Creature — Lizard, 3/3
//!
//! When this creature dies, create three 1/1 green Saproling creature tokens.
// End of the generated card header.
// Phase draft 6b6924684cf2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Sprouting Thrinax
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::SproutingThrinax
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &SAPROLING, 3))])
    .card()
    .creating(&[&SAPROLING]);
