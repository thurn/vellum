// Generated from the card store by `just card header`: notes go below the end marker.
//! Gallant Cavalry {3}{W}
//! Creature — Human Knight, 2/2
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! When this creature enters, create a 2/2 white Knight creature token with vigilance.
// End of the generated card header.
// Phase draft 72ed1de65919: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Gallant Cavalry
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::GallantCavalry
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&create_tokens(you(), &KNIGHT, 1))])
    .card()
    .creating(&[&KNIGHT]);
