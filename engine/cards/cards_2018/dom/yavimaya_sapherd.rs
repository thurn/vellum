// Generated from the card store by `just card header`: notes go below the end marker.
//! Yavimaya Sapherd {2}{G}
//! Creature — Fungus, 2/2
//!
//! When this creature enters, create a 1/1 green Saproling creature token.
// End of the generated card header.
// Phase draft e987838607a7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Yavimaya Sapherd
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::YavimayaSapherd
    .abilities(&[when_enters(&create_tokens(you(), &SAPROLING, 1))])
    .card()
    .creating(&[&SAPROLING]);
