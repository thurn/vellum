// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Warleader {2}{W}{W}
//! Creature — Cat Soldier, 4/4
//!
//! Whenever this creature attacks, create two 1/1 white Cat creature tokens with lifelink that are
//! tapped and attacking.
// End of the generated card header.
// Phase draft 3850c9602b74: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Leonin Warleader
static CAT: CardDef = Token::CatToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::LeoninWarleader
    .abilities(&[whenever_attacks(&create_attacking_tokens(
        you(),
        &CAT,
        2,
        each_opponent(),
    ))])
    .card()
    .creating(&[&CAT]);
