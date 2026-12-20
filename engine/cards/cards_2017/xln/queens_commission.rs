// Generated from the card store by `just card header`: notes go below the end marker.
//! Queen's Commission {2}{W}
//! Sorcery
//!
//! Create two 1/1 white Vampire creature tokens with lifelink.
// End of the generated card header.
// Phase draft 71fdd9320b61: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Queen's Commission
static VAMPIRE: CardDef = Token::VampireTokenW.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::QueensCommission
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &VAMPIRE, 2))])
    .card()
    .creating(&[&VAMPIRE]);
