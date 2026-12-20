// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghirapur Gearcrafter {2}{R}
//! Creature — Human Artificer, 2/1
//!
//! When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying.
//! (A creature with flying can't be blocked except by creatures with flying or reach.)
// End of the generated card header.
// Phase draft 5378af3bfb69: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Ghirapur Gearcrafter
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::GhirapurGearcrafter
    .abilities(&[when_enters(&create_tokens(you(), &THOPTER, 1))])
    .card()
    .creating(&[&THOPTER]);
