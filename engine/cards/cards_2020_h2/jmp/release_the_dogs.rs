// Generated from the card store by `just card header`: notes go below the end marker.
//! Release the Dogs {3}{W}
//! Sorcery
//!
//! Create four 1/1 white Dog creature tokens.
// End of the generated card header.
// Phase draft 266d18a27f35: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Release the Dogs
static DOG: CardDef = Token::DogToken.card();

pub static CARD: CardDef = Printed::ReleaseTheDogs
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &DOG, 4))])
    .card()
    .creating(&[&DOG]);
