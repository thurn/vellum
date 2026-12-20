// Generated from the card store by `just card header`: notes go below the end marker.
//! Pestered Wellguard {3}{U}
//! Creature — Merfolk Soldier, 3/2
//!
//! Whenever this creature becomes tapped, create a 1/1 blue and black Faerie creature token with
//! flying.
// End of the generated card header.
// Phase draft 9bf73ccc085e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Pestered Wellguard
static FAERIE: CardDef = Token::FaerieToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::PesteredWellguard
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&create_tokens(you(), &FAERIE, 1)),
    ])
    .card()
    .creating(&[&FAERIE]);
