// Generated from the card store by `just card header`: notes go below the end marker.
//! Enlightened Maniac {3}{U}
//! Creature — Human, 0/2
//!
//! When this creature enters, create a 3/2 colorless Eldrazi Horror creature token.
// End of the generated card header.
// Phase draft a47dcc1c5156: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Enlightened Maniac
static ELDRAZI_HORROR: CardDef = Token::EldraziHorrorToken.card();

pub static CARD: CardDef = Printed::EnlightenedManiac
    .abilities(&[when_enters(&create_tokens(you(), &ELDRAZI_HORROR, 1))])
    .card()
    .creating(&[&ELDRAZI_HORROR]);
