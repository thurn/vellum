// Generated from the card store by `just card header`: notes go below the end marker.
//! Scatter the Seeds {3}{G}{G}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Create three 1/1 green Saproling creature tokens.
// End of the generated card header.
// Phase draft a6c747fad8ee: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Scatter the Seeds
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::ScatterTheSeeds
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SAPROLING, 3))])
    .card()
    .creating(&[&SAPROLING]);
