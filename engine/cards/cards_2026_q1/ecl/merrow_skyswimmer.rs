// Generated from the card store by `just card header`: notes go below the end marker.
//! Merrow Skyswimmer {3}{W/U}{W/U}
//! Creature — Merfolk Soldier, 2/2
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Flying, vigilance
//! When this creature enters, create a 1/1 white and blue Merfolk creature token.
// End of the generated card header.
// Phase draft 9fa7fa70af46: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Merrow Skyswimmer
static MERFOLK: CardDef = Token::MerfolkToken.card();

pub static CARD: CardDef = Printed::MerrowSkyswimmer
    .keywords(
        Keywords::CONVOKE
            .union(Keywords::FLYING)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[when_enters(&create_tokens(you(), &MERFOLK, 1))])
    .card()
    .creating(&[&MERFOLK]);
