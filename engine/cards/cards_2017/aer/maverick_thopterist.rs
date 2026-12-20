// Generated from the card store by `just card header`: notes go below the end marker.
//! Maverick Thopterist {3}{U}{R}
//! Creature — Human Artificer, 2/2
//!
//! Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done
//! activating mana abilities pays for {1}.)
//! When this creature enters, create two 1/1 colorless Thopter artifact creature tokens with
//! flying.
// End of the generated card header.
// Phase draft 8465b736f278: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Maverick Thopterist
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::MaverickThopterist
    .keywords(Keywords::IMPROVISE)
    .abilities(&[when_enters(&create_tokens(you(), &THOPTER, 2))])
    .card()
    .creating(&[&THOPTER]);
