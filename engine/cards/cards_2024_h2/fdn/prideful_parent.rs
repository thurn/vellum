// Generated from the card store by `just card header`: notes go below the end marker.
//! Prideful Parent {2}{W}
//! Creature — Cat, 2/2
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! When this creature enters, create a 1/1 white Cat creature token.
// End of the generated card header.
// Phase draft f09fc0ebe5c0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Prideful Parent
static CAT: CardDef = Token::CatToken.card();

pub static CARD: CardDef = Printed::PridefulParent
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&create_tokens(you(), &CAT, 1))])
    .card()
    .creating(&[&CAT]);
