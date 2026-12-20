// Generated from the card store by `just card header`: notes go below the end marker.
//! Doomed Traveler {W}
//! Creature — Human Soldier, 1/1
//!
//! When this creature dies, create a 1/1 white Spirit creature token with flying.
// End of the generated card header.
// Phase draft b14e14dca408: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Doomed Traveler
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DoomedTraveler
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &SPIRIT, 1))])
    .card()
    .creating(&[&SPIRIT]);
