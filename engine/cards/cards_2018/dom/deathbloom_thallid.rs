// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathbloom Thallid {2}{B}
//! Creature — Fungus, 3/2
//!
//! When this creature dies, create a 1/1 green Saproling creature token.
// End of the generated card header.
// Phase draft f95809e9769b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Deathbloom Thallid
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::DeathbloomThallid
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &SAPROLING, 1))])
    .card()
    .creating(&[&SAPROLING]);
