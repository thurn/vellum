// Generated from the card store by `just card header`: notes go below the end marker.
//! Sprout {G}
//! Instant
//!
//! Create a 1/1 green Saproling creature token.
// End of the generated card header.
// Phase draft fa6fbbbcef68: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Sprout
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::Sprout
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SAPROLING, 1))])
    .card()
    .creating(&[&SAPROLING]);
